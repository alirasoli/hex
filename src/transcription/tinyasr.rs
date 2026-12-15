//! The TinyASR recognizer with TinyLID spoken-language detection.
//!
//! TinyASR models are small INT4 `.tzf` files shipped gzip-compressed, with
//! Silero VAD and an optional `tinypar` paragraph model. Language detection
//! runs TinyLID over the clip and restricts its guess to the languages the
//! loaded model supports.

use std::fs;
use std::io::Read;
use std::path::Path;

use color_eyre::eyre::{Result, WrapErr, bail, eyre};

use crate::transcription::models::{
    AUTO_LANGUAGE, ModelRuntime, TranscriptionModelId, TranscriptionSelection, is_installed,
    model_path, tinyasr_companions, validate,
};
use crate::transcription::transcript::{Heard, TimestampLevel, Transcript, TranscriptSegment};

pub struct TinyAsr {
    models: tinyasr::Models,
    lid: tinylid::Model,
    selection: TranscriptionSelection,
    supported_languages: Vec<&'static str>,
}

fn thread_count() -> usize {
    #[cfg(target_os = "macos")]
    if let Ok(output) = std::process::Command::new("sysctl")
        .args(["-n", "hw.perflevel0.physicalcpu"])
        .output()
        && let Ok(count) = String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse::<usize>()
        && count > 0
    {
        return count;
    }
    std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1)
        .min(8)
}

fn read_model(path: &Path) -> Result<Vec<u8>> {
    let bytes = fs::read(path)
        .wrap_err_with(|| format!("could not read TinyASR file {}", path.display()))?;
    if bytes.starts_with(&[0x1f, 0x8b]) {
        let mut decoded = Vec::new();
        flate2::read::GzDecoder::new(&bytes[..])
            .read_to_end(&mut decoded)
            .wrap_err_with(|| format!("could not decompress TinyASR file {}", path.display()))?;
        Ok(decoded)
    } else {
        Ok(bytes)
    }
}

fn words_text(words: &[tinyasr::Word]) -> String {
    let mut out = String::new();
    for word in words {
        if !out.is_empty() && !word.join && !word.text.starts_with(['\n', ' ']) {
            out.push(' ');
        }
        out.push_str(&word.text);
    }
    out
}

fn append_piece(text: &mut String, piece: &str) {
    if piece.is_empty() {
        return;
    }
    if !text.is_empty()
        && !text.ends_with(['\n', ' '])
        && !piece.starts_with(['\n', ' ', '.', ',', '!', '?', ';', ':', '؟', '،'])
    {
        text.push(' ');
    }
    text.push_str(piece);
}

fn words_to_segments(words: &[tinyasr::Word]) -> Vec<TranscriptSegment> {
    words
        .iter()
        .map(|word| TranscriptSegment {
            start_ms: (word.start.max(0.0) * 1000.0).round() as i64,
            end_ms: (word.end.max(word.start) * 1000.0).round() as i64,
            text: word.text.clone(),
        })
        .collect()
}

impl TinyAsr {
    pub fn load_selection(selection: &TranscriptionSelection) -> Result<Self> {
        let definition = validate(selection)?;
        if !is_installed(&definition, &selection.language) {
            bail!("{} is not installed", definition.name);
        }
        let path = model_path(&definition)?;
        let directory = path.parent().expect("model directory");
        let ModelRuntime::Gguf(artifact) = &definition.runtime else {
            bail!("{} is not a TinyASR model", definition.name);
        };
        let asr = read_model(&directory.join(artifact.local_name()))?;
        let [vad_artifact, lid_artifact, para_artifact] = tinyasr_companions();
        let vad = read_model(&directory.join(vad_artifact.local_name()))?;
        let lid_bytes = read_model(&directory.join(lid_artifact.local_name()))?;
        let para = read_model(&directory.join(para_artifact.local_name())).ok();

        let mut models = tinyasr::Models::load(tinyasr::Files {
            asr: &asr,
            vad: &vad,
        })
        .map_err(|error| eyre!("could not load TinyASR model: {error}"))?;
        if let Some(para) = para.as_deref() {
            models
                .set_para(Some(para))
                .map_err(|error| eyre!("could not load TinyASR paragraph model: {error}"))?;
        }
        models.set_threads(thread_count());
        let mut lid = tinylid::Model::from_bytes(&lid_bytes)
            .map_err(|error| eyre!("could not load TinyLID model: {error}"))?;
        lid.set_threads(thread_count());
        tracing::info!(
            model = %definition.name,
            languages = ?models.langs(),
            "loaded TinyASR model with TinyLID"
        );
        Ok(Self {
            models,
            lid,
            selection: selection.clone(),
            supported_languages: definition.languages.iter().copied().collect(),
        })
    }

    pub(crate) fn prewarm(&mut self) -> Result<()> {
        Ok(())
    }

    pub(crate) fn matches_selection(&self, selection: &TranscriptionSelection) -> bool {
        self.selection == *selection
    }

    pub(crate) fn selection(&self) -> Option<&TranscriptionSelection> {
        Some(&self.selection)
    }

    pub(crate) fn model_id(&self) -> Option<TranscriptionModelId> {
        Some(self.selection.model)
    }

    pub(crate) fn timestamps(&self) -> TimestampLevel {
        TimestampLevel::Word
    }

    fn detect_language(&self, samples: &[f32]) -> Option<String> {
        if samples.is_empty() {
            return self
                .supported_languages
                .first()
                .map(|code| (*code).to_owned());
        }
        let probs = self.lid.predict_parallel(samples, tinylid::Mode::Exact);
        let restricted = self.lid.restrict(&probs, &self.supported_languages);
        let mut best: Option<(&str, f32)> = None;
        for (index, code) in self.lid.languages().iter().enumerate() {
            let base = code.split(['-', '_']).next().unwrap_or(code);
            if !self
                .supported_languages
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(base))
            {
                continue;
            }
            let probability = restricted.get(index).copied().unwrap_or(0.0);
            if best.is_none_or(|(_, previous)| probability > previous) {
                best = Some((base, probability));
            }
        }
        best.map(|(code, _)| {
            self.supported_languages
                .iter()
                .find(|allowed| allowed.eq_ignore_ascii_case(code))
                .copied()
                .unwrap_or(code)
                .to_owned()
        })
        .or_else(|| {
            self.supported_languages
                .first()
                .map(|code| (*code).to_owned())
        })
    }

    fn language_for(&self, samples: &[f32], language: &str) -> String {
        if language == AUTO_LANGUAGE || language.is_empty() {
            self.detect_language(samples)
                .unwrap_or_else(|| self.selection.language.clone())
        } else {
            language.to_owned()
        }
    }

    fn run(
        &self,
        samples: &[f32],
        language: &str,
        timed: bool,
    ) -> Result<(
        String,
        Vec<TranscriptSegment>,
        Vec<TranscriptSegment>,
        String,
    )> {
        let language = self.language_for(samples, language);
        let langs = [language.as_str()];
        let transcription =
            tinyasr::Transcription::new(&self.models, samples, &langs, tinyasr::DEFAULT_BEAM);
        let mut text = String::new();
        let mut segments = Vec::new();
        let mut words_out = Vec::new();
        for words in transcription {
            if words.is_empty() {
                continue;
            }
            let piece = words_text(&words);
            append_piece(&mut text, &piece);
            if timed {
                let start_ms =
                    (words.first().map_or(0.0, |w| w.start).max(0.0) * 1000.0).round() as i64;
                let end_ms = (words
                    .last()
                    .map_or(0.0, |w| w.end)
                    .max(words.first().map_or(0.0, |w| w.start))
                    * 1000.0)
                    .round() as i64;
                segments.push(TranscriptSegment {
                    start_ms,
                    end_ms,
                    text: piece,
                });
                words_out.extend(words_to_segments(&words));
            }
        }
        Ok((text, segments, words_out, language))
    }

    pub(crate) fn transcribe_with_language(&mut self, samples: &[f32]) -> Result<Heard> {
        let language = self.selection.language.clone();
        let (text, _, _, heard_language) = self
            .run(samples, &language, false)
            .wrap_err("tinyasr transcription failed")?;
        Ok(Heard::new(text, Some(heard_language)))
    }

    pub(crate) fn transcribe_timed(&mut self, samples: &[f32]) -> Result<Transcript> {
        let language = self.selection.language.clone();
        let (text, segments, words, _) = self
            .run(samples, &language, true)
            .wrap_err("tinyasr transcription failed")?;
        Ok(Transcript {
            text,
            segments,
            words,
        })
    }

    pub(crate) fn transcribe_segments(&mut self, samples: &[f32]) -> Result<Transcript> {
        self.transcribe_timed(samples)
    }

    pub(crate) fn transcribe_segments_in(
        &mut self,
        samples: &[f32],
        language: &str,
    ) -> Result<Transcript> {
        let (text, segments, words, _) = self
            .run(samples, language, true)
            .wrap_err("tinyasr transcription failed")?;
        Ok(Transcript {
            text,
            segments,
            words,
        })
    }
}
