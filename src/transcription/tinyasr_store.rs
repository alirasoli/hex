//! TinyASR's model packs and shared files in Hex's flat models folder.
//!
//! Each asset is downloaded gzipped from the pinned Hugging Face revision,
//! checked against its compressed size and SHA-256, then uncompressed beside
//! its destination and moved into place. A receipt beside the uncompressed file
//! records the bytes written and the modification time, so an installed pack
//! is verified without keeping the gzip archive.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

use color_eyre::eyre::{Result, bail};
use flate2::read::GzDecoder;
use fs2::FileExt;
use serde::{Deserialize, Serialize};

use super::models::{
    ModelPreparationStage, check_canceled, delete_set_aside_in, lock_downloads, models_dir,
    modified_ns, replace_file, sha256_hex, write_json_atomically,
};
use super::tinyasr_catalog::{self as catalog, Asset, DEFAULT_PACK, PACKS, SHARED};

#[derive(Deserialize, Serialize)]
struct Receipt {
    gz_bytes: u64,
    gz_sha256: String,
    bytes: u64,
    modified_ns: u64,
}

fn destination(file: &str) -> Result<PathBuf> {
    Ok(models_dir()?.join(file))
}

fn partial_path(destination: &Path) -> PathBuf {
    let name = destination
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    destination.with_file_name(format!("{name}.tinyasr.partial"))
}

fn unpack_path(destination: &Path) -> PathBuf {
    let name = destination
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    destination.with_file_name(format!("{name}.unpack.partial"))
}

fn receipt_path(destination: &Path) -> PathBuf {
    let name = destination
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    destination.with_file_name(format!("{name}.tinyasr.verified.json"))
}

fn receipt_matches(destination: &Path, asset: &Asset) -> bool {
    let Ok(metadata) = fs::metadata(destination) else {
        return false;
    };
    let Ok(receipt) = fs::read(receipt_path(destination))
        .and_then(|data| serde_json::from_slice::<Receipt>(&data).map_err(Into::into))
    else {
        return false;
    };
    metadata.len() == receipt.bytes
        && receipt.gz_bytes == asset.gz_bytes
        && receipt.gz_sha256 == asset.gz_sha256
        && modified_ns(&metadata).is_some_and(|modified| modified == receipt.modified_ns)
}

fn installed_pack(language: &str) -> Option<&'static catalog::Pack> {
    let id = if language == "auto" {
        return None;
    } else {
        catalog::route(language)?.pack
    };
    catalog::pack(id)
}

fn shared_installed() -> bool {
    SHARED
        .iter()
        .all(|asset| destination(asset.file).is_ok_and(|path| receipt_matches(&path, asset)))
}

fn pack_installed(pack: &catalog::Pack) -> bool {
    destination(pack.asset.file).is_ok_and(|path| receipt_matches(&path, &pack.asset))
}

/// Packs whose `.tzf` and shared files are installed and verified, in
/// catalog order.
#[cfg(any(target_os = "macos", test))]
pub fn installed_packs() -> Vec<&'static catalog::Pack> {
    if !shared_installed() {
        return Vec::new();
    }
    PACKS.iter().filter(|pack| pack_installed(pack)).collect()
}

/// Compressed bytes `language` downloads: the shared files plus its routed
/// pack (Auto uses any installed pack, else the default).
pub fn download_bytes(language: &str) -> u64 {
    required_assets(language)
        .iter()
        .map(|asset| asset.gz_bytes)
        .sum()
}

/// Paths to an installed pack and the shared files it needs.
#[cfg(any(target_os = "macos", test))]
pub fn pack_paths(pack: &'static catalog::Pack) -> Result<(PathBuf, PathBuf, PathBuf, PathBuf)> {
    if !shared_installed() || !pack_installed(pack) {
        bail!("TinyASR is not installed. Open Settings to download it.");
    }
    let directory = models_dir()?;
    let asr = directory.join(pack.asset.file);
    let vad = directory.join(SHARED[0].file);
    let lid = directory.join(SHARED[1].file);
    let para = directory.join(SHARED[2].file);
    Ok((asr, vad, lid, para))
}

fn any_installed_pack() -> Option<&'static catalog::Pack> {
    PACKS.iter().find(|pack| pack_installed(pack))
}

fn auto_pack() -> &'static catalog::Pack {
    any_installed_pack()
        .or_else(|| catalog::pack(DEFAULT_PACK))
        .expect("the default TinyASR pack exists")
}

fn pack_for(language: &str) -> &'static catalog::Pack {
    if language == "auto" {
        auto_pack()
    } else {
        installed_pack(language)
            .or_else(|| catalog::route(language).and_then(|r| catalog::pack(r.pack)))
            .expect("a supported TinyASR language routes to a pack")
    }
}

fn required_assets(language: &str) -> Vec<&'static Asset> {
    let pack = pack_for(language);
    SHARED.iter().chain(std::iter::once(&pack.asset)).collect()
}

/// Whether every file needed for `language` is installed and matches its
/// verified-download receipt. Auto counts any installed pack plus the shared
/// files.
pub fn is_installed(language: &str) -> bool {
    if !shared_installed() {
        return false;
    }
    if language == "auto" {
        return any_installed_pack().is_some();
    }
    let Some(route) = catalog::route(language) else {
        return false;
    };
    let Some(pack) = catalog::pack(route.pack) else {
        return false;
    };
    pack_installed(pack)
}

/// Whether a pack file with no usable receipt is present (so a reinstall can
/// replace it).
fn exists_unverified(path: &Path) -> bool {
    path.is_file()
}

pub fn verify_installed(language: &str, canceled: &AtomicBool) -> Result<PathBuf> {
    check_canceled(canceled)?;
    let directory = models_dir()?;
    if !is_installed(language) {
        bail!("TinyASR is not installed. Open Settings to download it.");
    }
    // Re-check every required receipt under the download lock.
    let _lock = lock_downloads(&directory, canceled, || {})?;
    for asset in required_assets(language) {
        let path = directory.join(asset.file);
        if !receipt_matches(&path, asset) {
            bail!("TinyASR is no longer fully installed. Open Settings to download it.");
        }
    }
    Ok(directory)
}

pub fn download(
    language: &str,
    canceled: &AtomicBool,
    downloaded_bytes: &AtomicU64,
    stage: &AtomicU8,
) -> Result<()> {
    ModelPreparationStage::Downloading.store(stage);
    check_canceled(canceled)?;
    let directory = models_dir()?;
    fs::create_dir_all(&directory)?;
    let _lock = lock_downloads(&directory, canceled, || {})?;
    check_canceled(canceled)?;
    delete_set_aside_in(&directory);
    let assets = required_assets(language);
    let mut completed = 0_u64;
    for asset in &assets {
        check_canceled(canceled)?;
        let destination = directory.join(asset.file);
        if receipt_matches(&destination, asset) {
            completed += asset.gz_bytes;
            downloaded_bytes.store(completed, Ordering::Relaxed);
            continue;
        }
        ModelPreparationStage::Downloading.store(stage);
        let partial = partial_path(&destination);
        // A partial at the wrong size cannot resume.
        if fs::metadata(&partial)
            .ok()
            .is_some_and(|metadata| metadata.len() > asset.gz_bytes)
        {
            fs::remove_file(&partial)?;
        }
        let base = completed;
        let url = format!(
            "{}/{}/resolve/{}/models/{}.gz",
            super::hf_endpoint::endpoint(),
            catalog::REPOSITORY,
            catalog::REVISION,
            asset.file
        );
        let fetched = crate::net::download(
            &crate::net::Download {
                url: &url,
                user_agent: &format!("hex/{}", crate::VERSION),
                size: Some(asset.gz_bytes),
                canceled: Some(canceled),
            },
            &partial,
            |bytes| downloaded_bytes.store(base + bytes, Ordering::Relaxed),
        );
        if let Err(error) = fetched {
            check_canceled(canceled)?;
            let host = super::hf_endpoint::endpoint_host();
            bail!(
                "{error}\n\nCheck your connection, then retry, or choose a model file. \
                 On a managed network, ask IT to allow downloads from {host} and \
                 its download CDN. Download progress is kept for retry."
            );
        }
        check_canceled(canceled)?;
        ModelPreparationStage::Verifying.store(stage);
        verify_gz(&partial, asset)?;
        unpack(&partial, &destination, asset, canceled)?;
        fs::remove_file(&partial)?;
        completed += asset.gz_bytes;
        downloaded_bytes.store(completed, Ordering::Relaxed);
    }
    crate::durable::sync_directory(&directory)?;
    Ok(())
}

fn verify_gz(path: &Path, asset: &Asset) -> Result<()> {
    let metadata = fs::metadata(path)?;
    if metadata.len() != asset.gz_bytes {
        bail!(
            "downloaded {} bytes for {}, expected {}",
            metadata.len(),
            asset.file,
            asset.gz_bytes
        );
    }
    let digest = sha256_hex(path, None)?;
    if digest != asset.gz_sha256 {
        bail!("checksum mismatch for {}", asset.file);
    }
    Ok(())
}

fn unpack(gz: &Path, destination: &Path, asset: &Asset, canceled: &AtomicBool) -> Result<()> {
    let directory = destination.parent().expect("models directory");
    let unpacked = unpack_path(destination);
    let result = (|| -> Result<()> {
        let input = File::open(gz)?;
        let mut decoder = GzDecoder::new(input);
        let mut output = File::create(&unpacked)?;
        let mut buffer = vec![0_u8; 1024 * 1024];
        loop {
            check_canceled(canceled)?;
            let read = decoder.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            output.write_all(&buffer[..read])?;
        }
        output.sync_all()?;
        let metadata = fs::metadata(&unpacked)?;
        replace_file(&unpacked, destination)?;
        crate::durable::sync_directory(directory)?;
        let receipt = Receipt {
            gz_bytes: asset.gz_bytes,
            gz_sha256: asset.gz_sha256.to_owned(),
            bytes: metadata.len(),
            modified_ns: modified_ns(&metadata)
                .ok_or_else(|| color_eyre::eyre::eyre!("model modification time is unavailable"))?,
        };
        write_json_atomically(&receipt_path(destination), &receipt)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&unpacked);
    }
    result
}

/// Deletes every TinyASR pack, shared file, receipt, and partial download,
/// moving them to the Trash.
pub fn remove_installed() -> Result<()> {
    let directory = models_dir()?;
    if !directory.is_dir() {
        return Ok(());
    }
    let lock = File::create(directory.join(".download.lock"))?;
    match lock.try_lock_exclusive() {
        Ok(()) => {}
        Err(error) if crate::durable::lock_contended(&error) => {
            bail!("A model download is in progress. Try again when it finishes.")
        }
        Err(error) => return Err(error.into()),
    }
    delete_set_aside_in(&directory);
    let mut files = Vec::new();
    for asset in SHARED.iter().chain(PACKS.iter().map(|pack| &pack.asset)) {
        let path = directory.join(asset.file);
        files.push(path.clone());
        files.push(receipt_path(&path));
        files.push(partial_path(&path));
        files.push(unpack_path(&path));
    }
    for file in files {
        if !file.exists() && !exists_unverified(&file) {
            continue;
        }
        if let Err(error) = crate::meeting::move_to_trash(&file) {
            return Err(error.wrap_err(format!("could not delete {}", file.display())));
        }
    }
    crate::durable::sync_directory(&directory)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    fn temporary_models_dir() -> PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "hex-tinyasr-store-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        super::super::models::set_test_models_dir(Some(directory.clone()));
        directory
    }

    fn write_verified(directory: &Path, asset: &Asset) {
        let destination = directory.join(asset.file);
        fs::write(&destination, b"uncompressed fixture bytes").unwrap();
        let metadata = fs::metadata(&destination).unwrap();
        let receipt = Receipt {
            gz_bytes: asset.gz_bytes,
            gz_sha256: asset.gz_sha256.to_owned(),
            bytes: metadata.len(),
            modified_ns: modified_ns(&metadata).unwrap(),
        };
        write_json_atomically(&receipt_path(&destination), &receipt).unwrap();
    }

    #[test]
    fn receipt_requires_matching_bytes_time_and_source_metadata() {
        let directory =
            std::env::temp_dir().join(format!("hex-tinyasr-receipt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let asset = Asset {
            file: "fixture.tzf",
            gz_bytes: 12,
            gz_sha256: "0000000000000000000000000000000000000000000000000000000000000000",
        };
        write_verified(&directory, &asset);
        let destination = directory.join(asset.file);
        assert!(receipt_matches(&destination, &asset));

        let larger = Asset {
            gz_bytes: 13,
            ..asset
        };
        assert!(!receipt_matches(&destination, &larger));
        let other_hash = Asset {
            file: "fixture.tzf",
            gz_bytes: 12,
            gz_sha256: "1111111111111111111111111111111111111111111111111111111111111111",
        };
        assert!(!receipt_matches(&destination, &other_hash));

        let mut receipt: Receipt =
            serde_json::from_slice(&fs::read(receipt_path(&destination)).unwrap()).unwrap();
        receipt.modified_ns += 1;
        write_json_atomically(&receipt_path(&destination), &receipt).unwrap();
        assert!(!receipt_matches(&destination, &asset));

        fs::write(&destination, b"short").unwrap();
        assert!(!receipt_matches(&destination, &asset));
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn installed_packs_follow_verified_shared_and_pack_files() {
        let directory = temporary_models_dir();
        let canceled = AtomicBool::new(false);
        assert!(!is_installed("en"));
        assert!(!is_installed("auto"));
        assert!(!is_installed("mt"));
        assert!(installed_packs().is_empty());
        assert_eq!(
            download_bytes("en"),
            SHARED.iter().map(|asset| asset.gz_bytes).sum::<u64>()
                + catalog::pack(DEFAULT_PACK).unwrap().asset.gz_bytes
        );
        assert_eq!(download_bytes("auto"), download_bytes("en"));

        for asset in SHARED {
            write_verified(&directory, asset);
        }
        assert!(!is_installed("en"), "shared files alone are not a pack");
        assert!(!is_installed("auto"));

        let fr = catalog::route("fr").unwrap();
        let fr_pack = catalog::pack(fr.pack).unwrap();
        write_verified(&directory, &fr_pack.asset);
        assert!(is_installed("fr"));
        assert!(is_installed("de"));
        assert!(is_installed("auto"));
        assert!(!is_installed("en"));
        assert!(verify_installed("fr", &canceled).is_ok());
        assert!(verify_installed("en", &canceled).is_err());
        assert_eq!(
            installed_packs()
                .iter()
                .map(|pack| pack.id)
                .collect::<Vec<_>>(),
            [fr_pack.id]
        );
        assert_eq!(download_bytes("auto"), download_bytes("fr"));
        assert_eq!(
            pack_paths(fr_pack).unwrap().0,
            directory.join(fr_pack.asset.file)
        );
        assert!(pack_paths(catalog::pack(DEFAULT_PACK).unwrap()).is_err());

        // A changed pack file invalidates its receipt until downloaded again.
        fs::write(directory.join(fr_pack.asset.file), b"changed").unwrap();
        assert!(!is_installed("fr"));
        assert!(!is_installed("auto"));

        super::super::models::set_test_models_dir(None);
        let _ = fs::remove_dir_all(directory);
    }
}
