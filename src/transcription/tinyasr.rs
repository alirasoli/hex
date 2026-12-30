//! TinyASR: a per-language tiny recognizer with tinylid language detection.
//!
//! Every language has its own `.tzf` pack; all packs share Silero VAD,
//! tinylid, and tinypar. Offline runs detect the language under Auto and load
//! the installed pack that carries it; live streams use one language chosen
//! when the stream opens.

use std::sync::Arc;

use color_eyre::eyre::{Result, bail, eyre};
use tinyasr::lid;

use super::models::{
    AUTO_LANGUAGE, ModelDefinition, TranscriptionModelId, TranscriptionSelection, validate,
};
use super::tinyasr_catalog as catalog;
use super::tinyasr_store;
use super::transcript::{Heard, TimestampLevel, Transcript, TranscriptSegment};

pub(crate) struct TinyAsr {
    models: Arc<tinyasr::Models>,
    loaded_pack: &'static catalog::Pack,
    loaded_code: &'static str,
    lid: Arc<lid::Model>,
    selection: TranscriptionSelection,
}

impl TinyAsr {
    pub fn load_selection(selection: &TranscriptionSelection) -> Result<Self> {
        let definition = validate(selection)?;
        if !matches!(definition.runtime, super::models::ModelRuntime::TinyAsr) {
            bail!("{} is not TinyASR", definition.name);
        }
        let (pack, code) = choose_initial_pack(&definition, &selection.language)?;
        let (models, lid) = load_pack(pack)?;
        Ok(Self {
            models,
            loaded_pack: pack,
            loaded_code: code,
            lid,
            selection: selection.clone(),
        })
    }

    pub fn matches_selection(&self, selection: &TranscriptionSelection) -> bool {
        self.selection == *selection
    }

    pub fn model_id(&self) -> TranscriptionModelId {
        self.selection.model
    }

    pub fn selection(&self) -> &TranscriptionSelection {
        &self.selection
    }

    pub fn prewarm(&mut self) -> Result<()> {
        Ok(())
    }

    pub fn timestamps(&self) -> TimestampLevel {
        TimestampLevel::Word
    }

    fn ensure_pack(&mut self, pack: &'static catalog::Pack, code: &'static str) -> Result<()> {
        if self.loaded_pack.id == pack.id && self.loaded_code == code {
            return Ok(());
        }
        let (models, lid) = load_pack(pack)?;
        self.models = models;
        self.loaded_pack = pack;
        self.loaded_code = code;
        self.lid = lid;
        Ok(())
    }

    /// Detect the spoken language among installed packs for Auto, or pick the
    /// explicit routed pack and recognizer code.
    fn route_for(&mut self, audio: &[f32], language: &str) -> Result<(String, Option<String>)> {
        if language != AUTO_LANGUAGE {
            let route = catalog::route(language)
                .ok_or_else(|| eyre!("TinyASR does not support {language}"))?;
            let pack = catalog::pack(route.pack)
                .ok_or_else(|| eyre!("TinyASR pack {} is missing", route.pack))?;
            self.ensure_pack(pack, route.code)?;
            return Ok((route.code.to_owned(), None));
        }
        let packs = auto_packs(self.loaded_pack);
        let candidates = pack_candidates(&packs);
        let detected = self.lid.detect(audio, &candidates).map(|(code, _)| code);
        let (pack, code) = match detected.as_deref() {
            Some(detected) => {
                stream_route(self.loaded_pack, self.loaded_code, &packs, Some(detected))
            }
            None => (self.loaded_pack, self.loaded_code),
        };
        self.ensure_pack(pack, code)?;
        let reported = match detected.as_deref() {
            Some(detected) => catalog::hex_language(detected)
                .unwrap_or(detected)
                .to_owned(),
            None => catalog::hex_language(self.loaded_code)
                .unwrap_or(self.loaded_code)
                .to_owned(),
        };
        Ok((code.to_owned(), Some(reported)))
    }

    pub fn transcribe_with_language(&mut self, samples: &[f32]) -> Result<Heard> {
        let language = self.selection.language.clone();
        let (code, reported) = self.route_for(samples, &language)?;
        let transcript = transcribe_on(&self.models, &code, samples)?;
        Ok(Heard::new(transcript.text, reported))
    }

    pub fn transcribe_segments(&mut self, samples: &[f32]) -> Result<Transcript> {
        let language = self.selection.language.clone();
        let (code, _) = self.route_for(samples, &language)?;
        transcribe_on(&self.models, &code, samples)
    }

    pub fn transcribe_segments_in(
        &mut self,
        samples: &[f32],
        language: &str,
    ) -> Result<Transcript> {
        let (code, _) = self.route_for(samples, language)?;
        transcribe_on(&self.models, &code, samples)
    }

    pub fn transcribe_timed(&mut self, samples: &[f32]) -> Result<Transcript> {
        self.transcribe_segments(samples)
    }

    pub fn supports_streaming(&self) -> bool {
        true
    }

    pub fn streams_now(&self) -> bool {
        true
    }

    pub fn streams_buffered_parakeet(&mut self) -> bool {
        false
    }

    pub fn refresh_stream(&mut self) {}

    pub(crate) fn with_stream_feed<R>(
        &mut self,
        drive: impl FnOnce(&mut dyn super::engine::streaming::StreamFeed) -> R,
    ) -> Result<R, String> {
        let language = self.selection.language.clone();
        let mut stream = if language == AUTO_LANGUAGE {
            let packs = auto_packs(self.loaded_pack);
            let candidates = pack_candidates(&packs);
            let detect = AutoDetect {
                lid: Arc::clone(&self.lid),
                candidates,
                packs,
                buffered: Vec::new(),
                initial_pack: self.loaded_pack,
                initial_code: self.loaded_code,
            };
            TinyAsrStream::new_auto(Arc::clone(&self.models), detect)
        } else {
            let route = catalog::route(&language)
                .ok_or_else(|| format!("TinyASR does not support {language}"))?;
            let pack = catalog::pack(route.pack)
                .ok_or_else(|| format!("TinyASR pack {} is missing", route.pack))?;
            self.ensure_pack(pack, route.code)
                .map_err(|error| format!("{error:#}"))?;
            TinyAsrStream::new(Arc::clone(&self.models), route.code)
        }?;
        Ok(drive(&mut stream))
    }
}

/// Audio buffered before an Auto stream asks tinylid which language it hears.
const STREAM_DETECT_SAMPLES: usize = 2 * 16_000;

struct AutoDetect {
    lid: Arc<lid::Model>,
    candidates: Vec<&'static str>,
    packs: Vec<&'static catalog::Pack>,
    buffered: Vec<f32>,
    initial_pack: &'static catalog::Pack,
    initial_code: &'static str,
}

pub(crate) struct TinyAsrStream {
    // `Session` borrows `models`; it is declared first so it drops first.
    session: Option<tinyasr::Session<'static>>,
    models: Option<Arc<tinyasr::Models>>,
    code: String,
    detect: Option<AutoDetect>,
    committed: Vec<tinyasr::Word>,
    open: Vec<tinyasr::Word>,
    tail: Vec<tinyasr::Word>,
    finished: bool,
}

impl TinyAsrStream {
    fn new(models: Arc<tinyasr::Models>, code: &str) -> Result<Self, String> {
        let session = tinyasr::Session::new(models.as_ref(), code, tinyasr::Options::default())?;
        let code = session.lang().to_owned();
        // SAFETY: `session` borrows the `Models` held by the `models` field in
        // the same struct. `session` is declared before `models`, so it is
        // dropped first and the pointee outlives every borrow.
        let session: tinyasr::Session<'static> = unsafe { std::mem::transmute(session) };
        Ok(Self {
            session: Some(session),
            models: Some(models),
            code,
            detect: None,
            committed: Vec::new(),
            open: Vec::new(),
            tail: Vec::new(),
            finished: false,
        })
    }

    fn new_auto(models: Arc<tinyasr::Models>, detect: AutoDetect) -> Result<Self, String> {
        Ok(Self {
            session: None,
            models: Some(models),
            code: String::new(),
            detect: Some(detect),
            committed: Vec::new(),
            open: Vec::new(),
            tail: Vec::new(),
            finished: false,
        })
    }

    /// Decides the language of an Auto stream from its buffered audio and
    /// starts its session with the matching installed pack.
    fn start_auto(&mut self) -> Result<(), String> {
        let Some(mut detect) = self.detect.take() else {
            return Ok(());
        };
        let detected = detect.lid.detect(&detect.buffered, &detect.candidates);
        let (pack, code) = stream_route(
            detect.initial_pack,
            detect.initial_code,
            &detect.packs,
            detected.as_ref().map(|(code, _)| code.as_str()),
        );
        let models = if pack.id == detect.initial_pack.id {
            self.models
                .clone()
                .ok_or_else(|| "the stream is closed".to_owned())?
        } else {
            let (models, _) = load_pack(pack).map_err(|error| format!("{error:#}"))?;
            self.models = Some(Arc::clone(&models));
            models
        };
        let session = tinyasr::Session::new(models.as_ref(), code, tinyasr::Options::default())?;
        let code = session.lang().to_owned();
        // SAFETY: `session` borrows `models`, which is stored in this struct's
        // `models` field, declared after `session` so it drops later.
        let session: tinyasr::Session<'static> = unsafe { std::mem::transmute(session) };
        self.session = Some(session);
        self.code = code;
        self.models = Some(models);
        let buffered = std::mem::take(&mut detect.buffered);
        self.feed_session(&buffered)
    }

    fn feed_session(&mut self, samples: &[f32]) -> Result<(), String> {
        let Some(session) = self.session.as_mut() else {
            return Err("the stream is closed".into());
        };
        let events = session.push(samples);
        self.apply(events);
        Ok(())
    }

    fn apply(&mut self, events: Vec<tinyasr::Event>) {
        for event in events {
            match event {
                tinyasr::Event::Commit(words) => {
                    self.committed.extend(words);
                    self.open.clear();
                    self.tail.clear();
                }
                tinyasr::Event::Replace(words) => {
                    self.committed = words;
                    self.open.clear();
                    self.tail.clear();
                }
                tinyasr::Event::Partial { open, tail } => {
                    self.open = open;
                    self.tail = tail;
                }
                tinyasr::Event::Eou { .. } => {}
            }
        }
    }
}

impl super::engine::streaming::StreamFeed for TinyAsrStream {
    fn feed(&mut self, samples: &[f32]) -> Result<(), String> {
        if self.finished {
            return Err("the stream has already finished".into());
        }
        if let Some(detect) = self.detect.as_mut() {
            detect.buffered.extend_from_slice(samples);
            if detect.buffered.len() >= STREAM_DETECT_SAMPLES {
                self.start_auto()?;
            }
            return Ok(());
        }
        self.feed_session(samples)
    }

    fn finalize(&mut self) -> Result<String, String> {
        if !self.finished {
            self.finished = true;
            if self.detect.is_some() {
                self.start_auto()?;
            }
            if let Some(session) = self.session.as_mut() {
                let events = session.finish();
                self.apply(events);
            }
            self.open.clear();
            self.tail.clear();
        }
        let text = words_text(&self.committed);
        Ok(crate::transcription::subtitle_credits::strip(&text).map_or(text, |(kept, _)| kept))
    }

    fn partial(&self) -> super::engine::Partial {
        let stable = words_text(
            &self
                .committed
                .iter()
                .chain(self.open.iter())
                .cloned()
                .collect::<Vec<_>>(),
        );
        let tentative = words_text(&self.tail);
        super::engine::Partial { stable, tentative }
    }

    fn text_start_ms(&self) -> Option<u64> {
        self.committed
            .iter()
            .chain(self.open.iter())
            .chain(self.tail.iter())
            .map(|word| (word.start.max(0.0) * 1000.0) as u64)
            .min()
    }

    fn text_end_ms(&self) -> Option<u64> {
        self.committed
            .iter()
            .chain(self.open.iter())
            .chain(self.tail.iter())
            .map(|word| (word.end.max(0.0) * 1000.0) as u64)
            .filter(|&end| end > 0)
            .max()
    }

    fn language_tags(&self) -> Vec<String> {
        if self.code.is_empty() {
            Vec::new()
        } else {
            vec![self.code.clone()]
        }
    }
}

fn load_pack(pack: &'static catalog::Pack) -> Result<(Arc<tinyasr::Models>, Arc<lid::Model>)> {
    let (asr, vad, lid_path, para) = tinyasr_store::pack_paths(pack)?;
    let vad_bytes =
        std::fs::read(&vad).map_err(|error| eyre!("could not read {}: {error}", vad.display()))?;
    let mut models = tinyasr::Models::load_file(&asr, &vad)
        .map_err(|error| eyre!("could not load TinyASR {}: {error}", pack.id))?;
    models
        .set_para_file(Some(&para))
        .map_err(|error| eyre!("could not load tinypar: {error}"))?;
    let threads = std::thread::available_parallelism()
        .map(|count| count.get().min(8))
        .unwrap_or(1);
    models.set_threads(threads);
    let mut lid = lid::Model::from_file(&lid_path)
        .map_err(|error| eyre!("could not load tinylid: {error}"))?;
    lid.set_vad(&vad_bytes)
        .map_err(|error| eyre!("could not load Silero VAD for tinylid: {error}"))?;
    lid.set_threads(threads);
    Ok((Arc::new(models), Arc::new(lid)))
}

fn choose_initial_pack(
    definition: &ModelDefinition,
    language: &str,
) -> Result<(&'static catalog::Pack, &'static str)> {
    if language != AUTO_LANGUAGE {
        let route = catalog::route(language)
            .ok_or_else(|| eyre!("{} does not support {language}", definition.name))?;
        let pack = catalog::pack(route.pack)
            .ok_or_else(|| eyre!("TinyASR pack {} is missing", route.pack))?;
        return Ok((pack, route.code));
    }
    let pack = tinyasr_store::installed_packs()
        .into_iter()
        .next()
        .or_else(|| catalog::pack(catalog::DEFAULT_PACK))
        .ok_or_else(|| eyre!("TinyASR default pack is missing from the catalog"))?;
    let code = if pack.languages.contains(&"en") {
        "en"
    } else {
        pack.languages
            .first()
            .copied()
            .ok_or_else(|| eyre!("TinyASR pack {} lists no languages", pack.id))?
    };
    Ok((pack, code))
}

fn find_code(pack: &'static catalog::Pack, detected: &str) -> Option<&'static str> {
    pack.languages.iter().copied().find(|code| {
        code.eq_ignore_ascii_case(detected)
            || (catalog::hex_language(code).is_some()
                && catalog::hex_language(code) == catalog::hex_language(detected))
    })
}

fn find_in_packs(
    packs: &[&'static catalog::Pack],
    detected: &str,
) -> Option<(&'static catalog::Pack, &'static str)> {
    packs
        .iter()
        .find_map(|pack| find_code(pack, detected).map(|code| (*pack, code)))
}

/// Installed packs, or just the loaded pack when none is listed.
fn auto_packs(loaded: &'static catalog::Pack) -> Vec<&'static catalog::Pack> {
    let mut packs = tinyasr_store::installed_packs();
    if !packs.iter().any(|pack| pack.id == loaded.id) {
        packs.push(loaded);
    }
    packs
}

fn pack_candidates(packs: &[&'static catalog::Pack]) -> Vec<&'static str> {
    let mut codes = Vec::new();
    for pack in packs {
        for code in pack.languages {
            if !codes.contains(code) {
                codes.push(*code);
            }
        }
    }
    codes
}

/// The pack and code an Auto run picked: the loaded pack when it carries the
/// detected language (English lives in several packs), else an installed pack
/// that has it.
fn stream_route(
    loaded_pack: &'static catalog::Pack,
    loaded_code: &'static str,
    packs: &[&'static catalog::Pack],
    detected: Option<&str>,
) -> (&'static catalog::Pack, &'static str) {
    let Some(detected) = detected else {
        return (loaded_pack, loaded_code);
    };
    if let Some(code) = find_code(loaded_pack, detected) {
        return (loaded_pack, code);
    }
    find_in_packs(packs, detected).unwrap_or((loaded_pack, loaded_code))
}

fn transcribe_on(models: &tinyasr::Models, code: &str, samples: &[f32]) -> Result<Transcript> {
    let mut run = tinyasr::Transcription::new(models, code, tinyasr::DEFAULT_BEAM)
        .map_err(|error| eyre!("TinyASR could not start: {error}"))?;
    run.push(samples);
    run.finish();
    let mut segments = Vec::new();
    let mut words = Vec::new();
    for piece in run {
        if piece.is_empty() {
            continue;
        }
        let start = piece.first().map_or(0.0, |word| word.start);
        let end = piece.last().map_or(start, |word| word.end);
        segments.push(TranscriptSegment {
            start_ms: ms(start),
            end_ms: ms(end.max(start)),
            text: words_text(&piece),
        });
        words.extend(piece);
    }
    let word_segments = words
        .iter()
        .map(|word| TranscriptSegment {
            start_ms: ms(word.start),
            end_ms: ms(word.end.max(word.start)),
            text: word.text.clone(),
        })
        .collect();
    Ok(Transcript {
        text: words_text(&words),
        segments,
        words: word_segments,
    })
}

fn words_text(words: &[tinyasr::Word]) -> String {
    let mut text = String::new();
    for word in words {
        if word.text.is_empty() || word.text == "\n" || word.text == "\n\n" {
            continue;
        }
        if !text.is_empty() && !word.join {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    text.trim().to_owned()
}

fn ms(seconds: f32) -> i64 {
    (seconds.max(0.0) as f64 * 1000.0).round() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, join: bool, start: f32, end: f32) -> tinyasr::Word {
        tinyasr::Word {
            text: text.to_owned(),
            start,
            end,
            join,
        }
    }

    #[test]
    fn words_text_joins_by_mark_and_skips_blank_lines() {
        let words = [
            word("Hello", false, 0.0, 0.2),
            word("\n", false, 0.2, 0.2),
            word("world", false, 0.2, 0.5),
            word(",", true, 0.5, 0.5),
            word("再", true, 0.5, 0.6),
            word("见", true, 0.6, 0.7),
        ];
        assert_eq!(words_text(&words), "Hello world,再见");
        assert_eq!(words_text(&[]), "");
    }

    #[test]
    fn stream_route_prefers_the_loaded_pack_then_installed_packs() {
        let en_ru_uk = catalog::pack("en-ru-uk").unwrap();
        let fr_de = catalog::pack("fr-de").unwrap();
        let en_es_it_pt = catalog::pack("en-es-it-pt").unwrap();
        let packs = [en_ru_uk, fr_de];
        let route = |loaded, code, detected| {
            let (pack, code) = stream_route(loaded, code, &packs, detected);
            (pack.id, code)
        };
        assert_eq!(route(en_ru_uk, "en", Some("en")), ("en-ru-uk", "en"));
        // "en" is in both packs; the loaded one wins.
        assert_eq!(route(en_es_it_pt, "en", Some("en")), ("en-es-it-pt", "en"));
        assert_eq!(route(en_ru_uk, "en", Some("fr")), ("fr-de", "fr"));
        assert_eq!(route(en_ru_uk, "en", Some("de")), ("fr-de", "de"));
        // Unknown or uninstalled detections keep the loaded pack.
        assert_eq!(
            route(en_ru_uk, "en", Some("no-Nynorsk")),
            ("en-ru-uk", "en")
        );
        assert_eq!(route(en_ru_uk, "en", Some("zh-Hant")), ("en-ru-uk", "en"));
        assert_eq!(route(en_ru_uk, "en", None), ("en-ru-uk", "en"));
    }

    #[test]
    fn pack_candidates_are_unique_in_pack_order() {
        let packs: Vec<_> = ["en-ru-uk", "fr-de", "en-es-it-pt"]
            .into_iter()
            .map(|id| catalog::pack(id).unwrap())
            .collect();
        let candidates = pack_candidates(&packs);
        let mut unique = candidates.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(candidates.len(), unique.len());
        assert!(candidates.contains(&"en"));
        assert!(candidates.contains(&"fr"));
        assert!(candidates.contains(&"it"));
    }

    #[test]
    fn explicit_pack_choice_follows_catalog_routes() {
        let definition = crate::transcription::models::definition(
            super::super::models::TranscriptionModelId::TinyAsr,
        );
        let (pack, code) = choose_initial_pack(&definition, "ku").unwrap();
        assert_eq!((pack.id, code), ("ku", "ku-Kurmanji"));
        let (pack, code) = choose_initial_pack(&definition, "zh").unwrap();
        assert_eq!((pack.id, code), ("zh", "zh-Hans"));
        assert!(choose_initial_pack(&definition, "mt").is_err());
    }

    #[test]
    fn auto_pack_choice_defaults_when_no_pack_is_installed() {
        let directory =
            std::env::temp_dir().join(format!("hex-tinyasr-choose-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        super::super::models::set_test_models_dir(Some(directory.clone()));
        let definition = crate::transcription::models::definition(
            super::super::models::TranscriptionModelId::TinyAsr,
        );
        let (pack, code) = choose_initial_pack(&definition, AUTO_LANGUAGE).unwrap();
        assert_eq!((pack.id, code), (catalog::DEFAULT_PACK, "en"));
        super::super::models::set_test_models_dir(None);
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn milliseconds_round_and_clamp() {
        assert_eq!(ms(-1.0), 0);
        assert_eq!(ms(0.0005), 1);
        assert_eq!(ms(1.2345), 1235);
    }
}
