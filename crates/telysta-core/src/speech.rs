//! Bounded, non-authoritative basic speech. Phones come from a validated actual
//! utterance, never orthography. Acoustic defaults are a creative engineering
//! preset, not measurements, language phonology, or a natural-speaker model.
use crate::preview::{phonology::Segment, Utterance};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{f64::consts::PI, fmt};

pub const PLAN_SCHEMA: &str = "telysta-pronunciation-plan.v1";
pub const RENDERER: &str = "telysta-basic-source-filter.v1";
pub const PRESET: &str = "telysta-finite-neutral-approximation.v1";
pub const SAMPLE_RATE: u32 = 24_000;
const MAX_FRAMES: u32 = SAMPLE_RATE * 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeechError {
    UnsupportedProfile,
    UnsupportedSegment(Segment),
    EmptyWord,
    BudgetExceeded,
}
impl fmt::Display for SpeechError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "basic speech: {self:?}")
    }
}
impl std::error::Error for SpeechError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedPhone {
    pub segment: Segment,
    pub segment_index: usize,
    pub start_sample: u32,
    pub sample_count: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedWord {
    pub word_index: usize,
    pub phones: Vec<PlannedPhone>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedSilence {
    pub start_sample: u32,
    pub sample_count: u32,
}

/// Only a validated utterance can create this plan. No JSON import capability is
/// exposed. Formal application responses attach the saved revision's identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PronunciationPlan {
    schema_version: &'static str,
    renderer: &'static str,
    acoustic_preset: &'static str,
    profile: &'static str,
    utterance_sha256: String,
    sample_rate: u32,
    channels: u16,
    pcm_format: &'static str,
    total_samples: u32,
    words: Vec<PlannedWord>,
    silences: Vec<PlannedSilence>,
    limitations: Vec<&'static str>,
}
impl PronunciationPlan {
    pub fn from_utterance(utterance: &Utterance) -> Result<Self, SpeechError> {
        let serialized = serde_json::to_vec(utterance).expect("validated utterance projection");
        let mut cursor = 0u32;
        let mut words = vec![];
        let mut silences = vec![];
        let mut pause = |cursor: &mut u32, ms: u32| -> Result<(), SpeechError> {
            let count = ms * SAMPLE_RATE / 1000;
            silences.push(PlannedSilence {
                start_sample: *cursor,
                sample_count: count,
            });
            *cursor = cursor
                .checked_add(count)
                .ok_or(SpeechError::BudgetExceeded)?;
            Ok(())
        };
        pause(&mut cursor, 30)?;
        if utterance.words().is_empty() || utterance.words().len() > 16 {
            return Err(SpeechError::BudgetExceeded);
        }
        for (word_index, word) in utterance.words().iter().enumerate() {
            if word_index > 0 {
                pause(&mut cursor, 70)?;
            }
            let segments = word.segments();
            if segments.is_empty() {
                return Err(SpeechError::EmptyWord);
            }
            let mut phones = vec![];
            for (segment_index, segment) in segments.into_iter().enumerate() {
                let count = duration_ms(segment)? * SAMPLE_RATE / 1000;
                phones.push(PlannedPhone {
                    segment,
                    segment_index,
                    start_sample: cursor,
                    sample_count: count,
                });
                cursor = cursor
                    .checked_add(count)
                    .ok_or(SpeechError::BudgetExceeded)?;
                if cursor > MAX_FRAMES {
                    return Err(SpeechError::BudgetExceeded);
                }
            }
            words.push(PlannedWord { word_index, phones });
        }
        pause(&mut cursor, 100)?;
        if cursor > MAX_FRAMES {
            return Err(SpeechError::BudgetExceeded);
        }
        Ok(Self {
            schema_version: PLAN_SCHEMA,
            renderer: RENDERER,
            acoustic_preset: PRESET,
            profile: utterance.profile(),
            utterance_sha256: format!("{:x}", Sha256::digest(serialized)),
            sample_rate: SAMPLE_RATE,
            channels: 1,
            pcm_format: "s16le",
            total_samples: cursor,
            words,
            silences,
            limitations: vec![
                "基础源滤波合成近似，非自然人声；未验证辨音率。",
                "固定教学时长和词间停顿；未建模重音、声调、语调或音位长度。",
                "鼻音与塞音过渡为简化近似，不代表真实说话人或历史口音。",
                "受测构建内确定；未声明跨平台浮点PCM逐字节一致。",
            ],
        })
    }
    pub fn words(&self) -> &[PlannedWord] {
        &self.words
    }
    pub fn total_samples(&self) -> u32 {
        self.total_samples
    }
    /// This renderer cannot mutate the source language or consume its RNG.
    pub fn render(&self) -> RenderedSpeech {
        render(self)
    }
}
// The v1 acoustic preset has a frozen twelve-phone domain. New typed language
// sounds remain fully pronounceable as representations but are rejected before
// producing an audio plan; no inherited acoustic table is invented for them.
#[derive(Clone, Copy)]
enum AcousticPhone {
    P,
    T,
    K,
    M,
    N,
    S,
    A,
    I,
    U,
    B,
    D,
    G,
}
impl TryFrom<Segment> for AcousticPhone {
    type Error = SpeechError;
    fn try_from(segment: Segment) -> Result<Self, Self::Error> {
        Ok(match segment {
            Segment::P => Self::P,
            Segment::T => Self::T,
            Segment::K => Self::K,
            Segment::M => Self::M,
            Segment::N => Self::N,
            Segment::S => Self::S,
            Segment::A => Self::A,
            Segment::I => Self::I,
            Segment::U => Self::U,
            Segment::B => Self::B,
            Segment::D => Self::D,
            Segment::G => Self::G,
            other => return Err(SpeechError::UnsupportedSegment(other)),
        })
    }
}
fn duration_ms(segment: Segment) -> Result<u32, SpeechError> {
    use AcousticPhone::*;
    Ok(match AcousticPhone::try_from(segment)? {
        A | I | U => 160,
        M | N => 110,
        S => 120,
        P | T | K => 100,
        B | D | G => 90,
    })
}

#[derive(Debug, Clone)]
pub struct RenderedSpeech {
    pcm: Vec<i16>,
}
impl RenderedSpeech {
    pub fn pcm(&self) -> &[i16] {
        &self.pcm
    }
    pub fn wav_sha256(&self) -> String {
        format!("{:x}", Sha256::digest(self.wav()))
    }
    pub fn wav(&self) -> Vec<u8> {
        let size = self.pcm.len() as u32 * 2;
        let mut out = Vec::with_capacity(size as usize + 44);
        out.extend(b"RIFF");
        out.extend((size + 36).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16u32.to_le_bytes());
        out.extend(1u16.to_le_bytes());
        out.extend(1u16.to_le_bytes());
        out.extend(SAMPLE_RATE.to_le_bytes());
        out.extend((SAMPLE_RATE * 2).to_le_bytes());
        out.extend(2u16.to_le_bytes());
        out.extend(16u16.to_le_bytes());
        out.extend(b"data");
        out.extend(size.to_le_bytes());
        for sample in &self.pcm {
            out.extend(sample.to_le_bytes());
        }
        out
    }
}

struct Resonator {
    radius: f64,
    coefficient: f64,
    prior: f64,
    older: f64,
}
impl Resonator {
    fn new(hz: f64, bandwidth: f64) -> Self {
        let radius = (-PI * bandwidth / f64::from(SAMPLE_RATE)).exp();
        Self {
            radius,
            coefficient: 2.0 * radius * (2.0 * PI * hz / f64::from(SAMPLE_RATE)).cos(),
            prior: 0.0,
            older: 0.0,
        }
    }
    fn step(&mut self, input: f64) -> f64 {
        let out = (1.0 - self.radius) * input + self.coefficient * self.prior
            - self.radius * self.radius * self.older;
        self.older = self.prior;
        self.prior = out;
        out
    }
}
fn formants(segment: Segment) -> [f64; 3] {
    use AcousticPhone::*;
    // Original engineering defaults. They are not copied synthesizer tables or
    // fitted measurements of this fictional language; changing them versions preset.
    match AcousticPhone::try_from(segment).expect("validated acoustic plan") {
        A => [750.0, 1200.0, 2500.0],
        I => [300.0, 2200.0, 3000.0],
        U => [350.0, 800.0, 2200.0],
        M => [250.0, 1100.0, 2100.0],
        N => [300.0, 1650.0, 2700.0],
        P | B => [500.0, 800.0, 1800.0],
        T | D => [450.0, 1800.0, 3500.0],
        K | G => [450.0, 1600.0, 2200.0],
        S => [450.0, 3500.0, 6000.0],
    }
}
fn noise(state: &mut u32) -> f64 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    f64::from(*state) / f64::from(u32::MAX) * 2.0 - 1.0
}
fn voiced(frame: u32) -> f64 {
    let phase = (f64::from(frame) * 120.0 / f64::from(SAMPLE_RATE)).fract();
    // A smooth short glottal pulse with a return phase, rich in harmonics.
    if phase < 0.4 {
        (PI * phase / 0.4).sin()
    } else {
        -0.25 * (PI * (phase - 0.4) / 0.6).sin()
    }
}
fn render(plan: &PronunciationPlan) -> RenderedSpeech {
    use AcousticPhone::*;
    let mut samples = vec![0.0; plan.total_samples as usize];
    let mut rng = 0x6d2b_79f5;
    for word in &plan.words {
        for (index, phone) in word.phones.iter().enumerate() {
            let acoustic = AcousticPhone::try_from(phone.segment).expect("validated acoustic plan");
            let formants = formants(phone.segment);
            let mut filters = [
                Resonator::new(formants[0], 80.0),
                Resonator::new(formants[1], 110.0),
                Resonator::new(formants[2], 160.0),
            ];
            let mut burst = Resonator::new(
                match acoustic {
                    P | B => 700.0,
                    T | D => 4500.0,
                    K | G => 2000.0,
                    _ => 5000.0,
                },
                1200.0,
            );
            let mut old_noise = 0.0;
            let mut dc_input = 0.0;
            let mut dc_output = 0.0;
            let prior = word.phones.get(index.wrapping_sub(1));
            let next = word.phones.get(index + 1);
            for offset in 0..phone.sample_count {
                let at = phone.start_sample + offset;
                let time = f64::from(offset) / f64::from(SAMPLE_RATE);
                let n = noise(&mut rng);
                let source = voiced(at);
                let mut sample = match acoustic {
                    A | I | U | M | N => {
                        // Brief place-conditioned F2 transition after consonants.
                        // Scheduling remains unchanged; no extra phone or silence.
                        let transition = (time / 0.025).min(1.0);
                        if let Some(p) = prior {
                            let from = formants_for_transition(p.segment);
                            let hz = from + (formants[1] - from) * transition;
                            filters[1].coefficient = 2.0
                                * filters[1].radius
                                * (2.0 * PI * hz / f64::from(SAMPLE_RATE)).cos();
                        }
                        filters[0].step(source)
                            + 0.65 * filters[1].step(source)
                            + 0.35 * filters[2].step(source)
                    }
                    S => {
                        let high = n - old_noise;
                        old_noise = n;
                        burst.step(high) * 0.7
                    }
                    P | T | K | B | D | G => {
                        let voiced_stop = matches!(acoustic, B | D | G);
                        // At the next phone boundary: voiced stops have 20ms
                        // release-to-onset, voiceless stops 40ms in this preset.
                        let release = if voiced_stop { 0.070 } else { 0.060 };
                        let closure = if voiced_stop && time < release {
                            0.035 * source
                        } else {
                            0.0
                        };
                        let elapsed = time - release;
                        let release_noise = if (0.0..0.012).contains(&elapsed) {
                            burst.step(n) * (1.0 - elapsed / 0.012)
                        } else {
                            0.0
                        };
                        let aspiration = if !voiced_stop
                            && next.is_some()
                            && (0.012..0.030).contains(&elapsed)
                        {
                            0.05 * n
                        } else {
                            0.0
                        };
                        closure + release_noise + aspiration
                    }
                };
                let fade = (f64::from(offset) / 120.0).min(1.0)
                    * (f64::from(phone.sample_count - 1 - offset) / 120.0).min(1.0);
                if matches!(acoustic, M | N) {
                    sample *= 0.7;
                }
                // Per-phone DC removal keeps declared inter-word silence exact;
                // fading after the filter prevents its reset producing a click.
                let high = sample - dc_input + 0.995 * dc_output;
                dc_input = sample;
                dc_output = high;
                samples[at as usize] = high * fade;
            }
            // Preset RMS balancing prevents tract resonance from making /a/
            // disappear under /i/ or nasal murmur. This is engineering gain,
            // not an empirical claim of equal perceived phonetic loudness.
            let slice = &mut samples
                [phone.start_sample as usize..(phone.start_sample + phone.sample_count) as usize];
            let rms =
                (slice.iter().map(|x| x * x).sum::<f64>() / f64::from(phone.sample_count)).sqrt();
            let target = match acoustic {
                A | I | U => 0.12,
                M | N => 0.09,
                S => 0.06,
                _ => 0.04,
            };
            if rms > 1e-12 {
                for sample in slice {
                    *sample *= target / rms;
                }
            }
        }
    }
    let peak = samples.iter().fold(0.0f64, |p, x| p.max(x.abs()));
    let scale = if peak > 0.0 {
        0.72 * f64::from(i16::MAX) / peak
    } else {
        0.0
    };
    RenderedSpeech {
        pcm: samples
            .into_iter()
            .map(|x| (x * scale).round().clamp(-32767.0, 32767.0) as i16)
            .collect(),
    }
}
fn formants_for_transition(segment: Segment) -> f64 {
    formants(segment)[1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preview::{
        history::{BuiltinChange, SpellingMode},
        Meaning, Noun, NounPhrase, Number, Polarity, Predicate, PreviewLanguage, SpeechAct, Tense,
    };
    fn meaning() -> Meaning {
        Meaning {
            subject: NounPhrase {
                noun: Noun::Hunter,
                number: Number::Plural,
            },
            predicate: Predicate::See,
            object: Some(NounPhrase {
                noun: Noun::Child,
                number: Number::Singular,
            }),
            polarity: Polarity::Negative,
            tense: Tense::Past,
            speech_act: SpeechAct::Statement,
        }
    }
    #[test]
    fn plan_uses_actual_words_and_no_morpheme_silences_or_deleted_phones() {
        let ancestor = PreviewLanguage::generate(42);
        let changed = ancestor
            .evolve(
                &[
                    BuiltinChange::IntervocalicVoicing.rule(),
                    BuiltinChange::FinalFrontVowelLoss.rule(),
                ],
                SpellingMode::Conservative,
            )
            .unwrap();
        let utterance = changed.realize(&meaning()).unwrap();
        let plan = PronunciationPlan::from_utterance(&utterance).unwrap();
        assert_eq!(plan.words.len(), utterance.words().len());
        assert_eq!(plan.silences.len(), utterance.words().len() + 1);
        for (word, source) in plan.words.iter().zip(utterance.words()) {
            assert_eq!(
                word.phones.iter().map(|p| p.segment).collect::<Vec<_>>(),
                source.segments()
            );
        }
        assert!(plan.words[1].phones.iter().any(|p| p.segment == Segment::D));
        assert_eq!(plan.words[0].phones.last().unwrap().segment, Segment::M);
        let old =
            PronunciationPlan::from_utterance(&ancestor.realize(&meaning()).unwrap()).unwrap();
        assert!(old.total_samples > plan.total_samples);
        assert!(
            old.words.iter().map(|w| w.phones.len()).sum::<usize>()
                > plan.words.iter().map(|w| w.phones.len()).sum::<usize>()
        );
    }
    #[test]
    fn spelling_changes_metadata_but_not_pcm_and_wav_is_bounded_valid_pcm() {
        let a = PreviewLanguage::generate(42)
            .evolve(
                &[BuiltinChange::FinalFrontVowelLoss.rule()],
                SpellingMode::Phonemic,
            )
            .unwrap();
        let b = PreviewLanguage::generate(42)
            .evolve(
                &[BuiltinChange::FinalFrontVowelLoss.rule()],
                SpellingMode::Conservative,
            )
            .unwrap();
        let p = PronunciationPlan::from_utterance(&a.realize(&meaning()).unwrap()).unwrap();
        let q = PronunciationPlan::from_utterance(&b.realize(&meaning()).unwrap()).unwrap();
        assert_ne!(p.utterance_sha256, q.utterance_sha256);
        let sound = p.render();
        assert_eq!(sound.pcm(), q.render().pcm());
        assert_eq!(sound.pcm(), p.render().pcm());
        let bytes = sound.wav();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..16], b"WAVEfmt ");
        assert_eq!(
            u32::from_le_bytes(bytes[40..44].try_into().unwrap()),
            p.total_samples * 2
        );
        assert_eq!(bytes.len(), 44 + p.total_samples as usize * 2);
        assert!(sound.pcm.iter().any(|s| *s != 0));
        assert!(sound.pcm.iter().all(|s| s.unsigned_abs() <= 23593));
        for silence in p.silences {
            assert!(sound.pcm[silence.start_sample as usize
                ..(silence.start_sample + silence.sample_count) as usize]
                .iter()
                .all(|s| *s == 0));
        }
    }
    #[test]
    fn every_typed_segment_has_distinct_non_silent_acoustic_branch() {
        let base = PronunciationPlan::from_utterance(
            &PreviewLanguage::generate(42).realize(&meaning()).unwrap(),
        )
        .unwrap();
        let mut hashes = std::collections::BTreeSet::new();
        for segment in Segment::ALL {
            let mut plan = base.clone();
            plan.words = vec![PlannedWord {
                word_index: 0,
                phones: vec![PlannedPhone {
                    segment,
                    segment_index: 0,
                    start_sample: 720,
                    sample_count: duration_ms(segment).unwrap() * SAMPLE_RATE / 1000,
                }],
            }];
            plan.total_samples = 720 + duration_ms(segment).unwrap() * SAMPLE_RATE / 1000 + 2400;
            let sound = plan.render();
            assert!(sound.pcm.iter().any(|s| *s != 0), "{segment:?}");
            assert!(
                hashes.insert(sound.wav_sha256()),
                "duplicate branch {segment:?}"
            );
        }
    }
}
