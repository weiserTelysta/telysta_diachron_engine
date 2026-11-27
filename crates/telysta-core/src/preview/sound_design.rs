//! ADR-016 typed sound preferences and bounded integer root selection.
//! No writer or project import; only PreviewLanguage validates and adopts roots.
use super::{history::paradigm_kinds, phonology::Segment as Sound, PreviewLanguage, ProfileId};
use crate::rng::{RngError, RngPath, RngTree};
use serde::{de, Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "telysta-sound-design.v1";
pub const MAX_MASS: u64 = 2_791_309_312_000;

pub fn rng_path(profile: ProfileId) -> &'static str {
    match profile {
        ProfileId::AgglutinativeV1 => "preview.sound_design_v1.agglutinative.lexicon",
        ProfileId::IsolatingSvoV1 => "preview.sound_design_v1.isolating_svo.lexicon",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RootShape {
    #[serde(rename = "CV")]
    Cv,
    #[serde(rename = "CVC")]
    Cvc,
    #[serde(rename = "CVCV")]
    Cvcv,
    #[serde(rename = "CVCCV")]
    Cvccv,
    #[serde(rename = "CVCVC")]
    Cvcvc,
}
impl RootShape {
    /// Frozen root-shape vocabulary for SoundDesign v1.
    pub const ALL: [Self; 5] = [Self::Cv, Self::Cvc, Self::Cvcv, Self::Cvccv, Self::Cvcvc];
    pub fn slots(self) -> &'static [bool] {
        match self {
            Self::Cv => &[false, true],
            Self::Cvc => &[false, true, false],
            Self::Cvcv => &[false, true, false, true],
            Self::Cvccv => &[false, true, false, false, true],
            Self::Cvcvc => &[false, true, false, true, false],
        }
    }
}

// Reject duplicate typed keys independently of the app's full-tree guard.
fn unique_map<'de, D, K, V>(deserializer: D) -> Result<BTreeMap<K, V>, D::Error>
where
    D: Deserializer<'de>,
    K: Deserialize<'de> + Ord,
    V: Deserialize<'de>,
{
    struct Visitor<K, V>(std::marker::PhantomData<(K, V)>);
    impl<'de, K: Deserialize<'de> + Ord, V: Deserialize<'de>> de::Visitor<'de> for Visitor<K, V> {
        type Value = BTreeMap<K, V>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a map with unique typed keys")
        }
        fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut out = BTreeMap::new();
            while let Some((key, value)) = map.next_entry()? {
                if out.insert(key, value).is_some() {
                    return Err(de::Error::custom("duplicate typed key"));
                }
            }
            Ok(out)
        }
    }
    deserializer.deserialize_map(Visitor(std::marker::PhantomData))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SoundDesign {
    pub schema_version: String,
    #[serde(deserialize_with = "unique_map")]
    pub phonemes: BTreeMap<Sound, u16>,
    #[serde(deserialize_with = "unique_map")]
    pub root_shapes: BTreeMap<RootShape, u16>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Invalid(&'static str),
    MissingGrammar {
        profile: ProfileId,
        sound: Sound,
        contributions: BTreeSet<String>,
    },
    InsufficientSpace(usize),
    Arithmetic,
    Random(RngError),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "sound design: {self:?}")
    }
}
impl std::error::Error for Error {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Candidate {
    pub shape: RootShape,
    pub sounds: Vec<Sound>,
    pub mass: u64,
}
impl Candidate {
    pub fn spelling(&self) -> String {
        self.sounds.iter().map(|s| s.symbol()).collect()
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Generated {
    pub roots: Vec<Candidate>,
    pub consumed_raw_draws: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundDesignReport {
    pub schema_version: &'static str,
    pub profile: &'static str,
    pub algorithm: &'static str,
    pub rng_path: &'static str,
    pub configuration: SoundDesign,
    pub root_candidate_count: usize,
    pub root_phone_counts: BTreeMap<Sound, u32>,
    pub root_shape_counts: BTreeMap<RootShape, u32>,
    pub ancestral_paradigm_phone_counts: BTreeMap<Sound, u32>,
    pub current_paradigm_phone_counts: BTreeMap<Sound, u32>,
    pub grammar_requirements: BTreeMap<Sound, BTreeSet<String>>,
}

fn phone_counts(sounds: impl Iterator<Item = Sound>) -> BTreeMap<Sound, u32> {
    let mut counts: BTreeMap<_, _> = Sound::CONFIGURABLE_ALL
        .into_iter()
        .map(|s| (s, 0))
        .collect();
    for sound in sounds {
        *counts.get_mut(&sound).expect("complete typed sound table") += 1;
    }
    counts
}

impl PreviewLanguage {
    pub fn sound_design_report(&self) -> Option<SoundDesignReport> {
        let configuration = self.generation()?.clone();
        let ancestor = self.ancestor();
        let consonants = configuration
            .phonemes
            .keys()
            .filter(|s| !s.is_vowel())
            .count();
        let vowels = configuration.phonemes.len() - consonants;
        let root_candidate_count = configuration
            .root_shapes
            .keys()
            .map(|shape| {
                shape
                    .slots()
                    .iter()
                    .map(|v| if *v { vowels } else { consonants })
                    .product::<usize>()
            })
            .sum();
        let mut root_shape_counts: BTreeMap<_, _> =
            RootShape::ALL.into_iter().map(|s| (s, 0)).collect();
        for root in ancestor.roots.values() {
            let shape = RootShape::ALL
                .into_iter()
                .find(|shape| {
                    shape.slots().len() == root.len()
                        && shape
                            .slots()
                            .iter()
                            .zip(root)
                            .all(|(v, s)| *v == s.is_vowel())
                })
                .expect("validated configured root shape");
            *root_shape_counts
                .get_mut(&shape)
                .expect("complete shape table") += 1;
        }
        Some(SoundDesignReport {
            schema_version: "telysta-sound-design-report.v1",
            profile: self.profile().as_str(),
            algorithm: "telysta-weighted-root-selection.v1",
            rng_path: rng_path(self.profile()),
            root_candidate_count,
            root_phone_counts: phone_counts(ancestor.roots.values().flatten().copied()),
            root_shape_counts,
            ancestral_paradigm_phone_counts: phone_counts(
                ancestor.paradigm_inventory().into_iter(),
            ),
            current_paradigm_phone_counts: phone_counts(self.paradigm_inventory().into_iter()),
            grammar_requirements: grammar_requirements(self.profile()),
            configuration,
        })
    }

    pub(super) fn sound_design_manual(&self) -> String {
        let Some(report) = self.sound_design_report() else {
            return String::new();
        };
        let mut out=format!("## 作者声音设计\n\n配置用于祖语生成；后继音变的实际音段另列，不重抽词根。候选空间：{}，已分配20个词根。权重是相对倾向，不是词频配额；全范式计数也不是篇章词频。候选恰好20个时，权重可改变词项分配而不改变总体音数。\n\n| 音 | 作者权重（—表示排除） | 祖语20根音数 | 祖语全范式音数 | 当前全范式音数 |\n|---|---|---|---|---|\n",report.root_candidate_count);
        for sound in Sound::CONFIGURABLE_ALL {
            out.push_str(&format!(
                "| /{}/ | {} | {} | {} | {} |\n",
                sound.symbol(),
                report
                    .configuration
                    .phonemes
                    .get(&sound)
                    .map_or("—".into(), |w| w.to_string()),
                report.root_phone_counts[&sound],
                report.ancestral_paradigm_phone_counts[&sound],
                report.current_paradigm_phone_counts[&sound]
            ));
        }
        out.push_str("\nC为辅音，V为元音；以下构型描述裸词根，语法词素可改变完整词形长度。\n\n| 根型 | 相对权重 | 实际词根数 |\n|---|---|---|\n");
        for shape in RootShape::ALL {
            let label = serde_json::to_value(shape).expect("typed shape");
            out.push_str(&format!(
                "| {} | {} | {} |\n",
                label.as_str().expect("shape string"),
                report
                    .configuration
                    .root_shapes
                    .get(&shape)
                    .map_or("—".into(), |w| w.to_string()),
                report.root_shape_counts[&shape]
            ));
        }
        out.push_str("\n所选语法的必需音（由实际词素贡献求得，不是所有语言的通用音）：\n\n");
        for (sound, contributions) in report.grammar_requirements {
            out.push_str(&format!(
                "- /{}/：{}\n",
                sound.symbol(),
                contributions.into_iter().collect::<Vec<_>>().join("、")
            ));
        }
        let plural = super::grammar::noun_phrase_words(
            self,
            super::NounPhrase {
                noun: super::Noun::Hunter,
                number: super::Number::Plural,
            },
        );
        out.push_str(&format!("\n完整形式例解：表示猎人的裸词根为 `{}`，该方案的复数表达为 `{}`，实际读音 /{}/。它由同一语法和音变内核实现；独立语法词保留词界，不能把所有语法贡献当作后缀。\n\n",
            self.spelling(super::Lexeme::Noun(super::Noun::Hunter)),plural.iter().map(|w|w.surface()).collect::<Vec<_>>().join(" "),plural.iter().map(|w|w.segments().iter().map(|s|s.symbol()).collect::<String>()).collect::<Vec<_>>().join(" ")));
        out
    }
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
fn multiply(a: u64, b: u64) -> Result<u64, Error> {
    a.checked_mul(b).ok_or(Error::Arithmetic)
}
fn sum(mut values: impl Iterator<Item = u64>) -> Result<u64, Error> {
    values.try_fold(0u64, |a, b| a.checked_add(b).ok_or(Error::Arithmetic))
}

/// Actual non-root contributions of this selected grammar. No independent
/// suffix table and no inference that every language needs these categories.
pub fn grammar_requirements(profile: ProfileId) -> BTreeMap<Sound, BTreeSet<String>> {
    let mut out: BTreeMap<Sound, BTreeSet<String>> = BTreeMap::new();
    for kind in paradigm_kinds().into_iter().flatten() {
        for sound in kind.grammatical_exponent(profile).into_iter().flatten() {
            out.entry(sound).or_default().insert(format!("{kind:?}"));
        }
    }
    out
}

impl SoundDesign {
    pub fn all_sounds(root_shapes: impl IntoIterator<Item = (RootShape, u16)>) -> Self {
        Self {
            schema_version: SCHEMA.into(),
            phonemes: Sound::CONFIGURABLE_ALL
                .into_iter()
                .map(|s| (s, 1))
                .collect(),
            root_shapes: root_shapes.into_iter().collect(),
        }
    }
    pub fn candidate_pool(&self) -> Result<Vec<Candidate>, Error> {
        if self.schema_version != SCHEMA {
            return Err(Error::Invalid("unknown sound design schema"));
        }
        if self.phonemes.is_empty() || self.root_shapes.is_empty() {
            return Err(Error::Invalid("empty sound or root-shape map"));
        }
        if self
            .phonemes
            .keys()
            .any(|s| !Sound::CONFIGURABLE_ALL.contains(s))
            || self
                .root_shapes
                .keys()
                .any(|shape| !RootShape::ALL.contains(shape))
        {
            return Err(Error::Invalid("sound or shape outside the v1 vocabulary"));
        }
        if self
            .phonemes
            .values()
            .chain(self.root_shapes.values())
            .any(|w| !(1..=16).contains(w))
        {
            return Err(Error::Invalid("weights must be integers 1..16"));
        }
        let normalize = |vowel: bool| -> BTreeMap<Sound, u64> {
            let group = self.phonemes.iter().filter(|(s, _)| s.is_vowel() == vowel);
            let divisor = group.clone().map(|(_, w)| u64::from(*w)).fold(0, gcd);
            group.map(|(s, w)| (*s, u64::from(*w) / divisor)).collect()
        };
        let consonants = normalize(false);
        let vowels = normalize(true);
        if consonants.is_empty() || vowels.is_empty() {
            return Err(Error::Invalid(
                "at least one consonant and one vowel required",
            ));
        }
        let c = sum(consonants.values().copied())?;
        let v = sum(vowels.values().copied())?;
        let shape_divisor = self
            .root_shapes
            .values()
            .map(|w| u64::from(*w))
            .fold(0, gcd);
        let mut pool = vec![];
        for (shape, weight) in &self.root_shapes {
            let slots = shape.slots();
            let count_v = slots.iter().filter(|v| **v).count() as u32;
            let count_c = slots.len() as u32 - count_v;
            let scale = multiply(
                c.checked_pow(3 - count_c).ok_or(Error::Arithmetic)?,
                v.checked_pow(2 - count_v).ok_or(Error::Arithmetic)?,
            )?;
            let mut partial = vec![(Vec::new(), u64::from(*weight) / shape_divisor)];
            for vowel in slots {
                let group = if *vowel { &vowels } else { &consonants };
                let mut next = vec![];
                for (stem, mass) in partial {
                    for (sound, weight) in group {
                        let mut sounds = stem.clone();
                        sounds.push(*sound);
                        next.push((sounds, multiply(mass, *weight)?));
                    }
                }
                partial = next;
            }
            pool.extend(
                partial
                    .into_iter()
                    .map(|(sounds, mass)| {
                        Ok(Candidate {
                            shape: *shape,
                            sounds,
                            mass: multiply(mass, scale)?,
                        })
                    })
                    .collect::<Result<Vec<_>, Error>>()?,
            );
        }
        if pool.len() < 20 {
            return Err(Error::InsufficientSpace(pool.len()));
        }
        if pool.len() > 70_235 || sum(pool.iter().map(|c| c.mass))? > MAX_MASS {
            return Err(Error::Arithmetic);
        }
        Ok(pool)
    }
    pub fn generate(&self, profile: ProfileId, seed: u64, budget: u64) -> Result<Generated, Error> {
        let mut pool = self.candidate_pool()?;
        self.check_grammar(profile)?;
        let path = RngPath::parse(rng_path(profile)).expect("versioned path");
        let mut rng = RngTree::new(seed)
            .budgeted_stream(&path, budget)
            .map_err(Error::Random)?;
        let mut roots = vec![];
        for _ in 0..20 {
            let draw = rng
                .uniform(sum(pool.iter().map(|c| c.mass))?)
                .map_err(Error::Random)?;
            roots.push(pool.remove(select_index(&pool, draw)?));
        }
        Ok(Generated {
            roots,
            consumed_raw_draws: rng.consumed_raw_draws(),
        })
    }

    pub fn validate_for(&self, profile: ProfileId) -> Result<(), Error> {
        self.candidate_pool()?;
        self.check_grammar(profile)
    }

    fn check_grammar(&self, profile: ProfileId) -> Result<(), Error> {
        for (sound, contributions) in grammar_requirements(profile) {
            if !self.phonemes.contains_key(&sound) {
                return Err(Error::MissingGrammar {
                    profile,
                    sound,
                    contributions,
                });
            }
        }
        Ok(())
    }
}

pub fn select_index(pool: &[Candidate], draw: u64) -> Result<usize, Error> {
    let mut end = 0u64;
    for (index, candidate) in pool.iter().enumerate() {
        end = end.checked_add(candidate.mass).ok_or(Error::Arithmetic)?;
        if draw < end {
            return Ok(index);
        }
    }
    Err(Error::Invalid("draw outside positive total mass"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinct_shapes_have_normalized_initial_mass_and_complete_candidate_space() {
        let mut design = SoundDesign::all_sounds(RootShape::ALL.into_iter().map(|s| (s, 1)));
        design.root_shapes.insert(RootShape::Cvc, 3);
        let pool = design.candidate_pool().unwrap();
        assert_eq!(pool.len(), 70_235);
        let mut masses = BTreeMap::new();
        let mut roots = BTreeSet::new();
        for candidate in pool {
            assert!(roots.insert(candidate.spelling()));
            *masses.entry(candidate.shape).or_insert(0u64) += candidate.mass;
        }
        // Independent closed-form oracle: 11 consonants,5 vowels; normalize
        // template population before comparing to the supplied 1:3:1:1:1.
        let common = 11u64.pow(3) * 5u64.pow(2);
        for (shape, mass) in masses {
            assert_eq!(mass, common * if shape == RootShape::Cvc { 3 } else { 1 });
        }
    }
    #[test]
    fn weighted_intervals_are_half_open_without_modulo_or_last_item_fallback() {
        let pool = [2, 1, 4]
            .into_iter()
            .map(|mass| Candidate {
                shape: RootShape::Cv,
                sounds: vec![],
                mass,
            })
            .collect::<Vec<_>>();
        let picks = (0..7)
            .map(|draw| select_index(&pool, draw).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(picks, vec![0, 0, 1, 2, 2, 2, 2]);
        assert!(select_index(&pool, 7).is_err());
    }
    #[test]
    fn same_seed_and_relative_group_scaling_preserve_roots_and_raw_draws() {
        let base = SoundDesign::all_sounds([(RootShape::Cvcv, 1), (RootShape::Cvcvc, 2)]);
        let mut scaled = base.clone();
        for (sound, w) in &mut scaled.phonemes {
            *w *= if sound.is_vowel() { 3 } else { 2 };
        }
        for w in scaled.root_shapes.values_mut() {
            *w *= 4;
        }
        for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
            for seed in [0, 1, 42, u64::MAX] {
                let a = base.generate(profile, seed, 4096).unwrap();
                let b = scaled.generate(profile, seed, 4096).unwrap();
                assert_eq!(a, b);
                assert_eq!(a.roots.len(), 20);
                assert!(a.consumed_raw_draws >= 20);
                assert_eq!(
                    a.roots
                        .iter()
                        .map(|c| c.spelling())
                        .collect::<BTreeSet<_>>()
                        .len(),
                    20
                );
            }
        }
    }
    #[test]
    fn actual_grammar_requirements_differ_and_missing_segment_is_not_reintroduced() {
        let mut design = SoundDesign::all_sounds([(RootShape::Cvcv, 1)]);
        design.phonemes.remove(&Sound::I);
        assert!(matches!(
            design.generate(ProfileId::AgglutinativeV1, 42, 4096),
            Err(Error::MissingGrammar {
                sound: Sound::I,
                ..
            })
        ));
        let generated = design
            .generate(ProfileId::IsolatingSvoV1, 42, 4096)
            .unwrap();
        assert!(generated
            .roots
            .iter()
            .all(|c| !c.sounds.contains(&Sound::I)));
        design.phonemes.remove(&Sound::N);
        assert!(matches!(
            design.generate(ProfileId::IsolatingSvoV1, 42, 4096),
            Err(Error::MissingGrammar {
                sound: Sound::N,
                ..
            })
        ));
    }
    #[test]
    fn aggregate_weight_sensitivity_and_exhausted_space_are_distinct() {
        let baseline = SoundDesign::all_sounds([(RootShape::Cv, 1), (RootShape::Cvc, 1)]);
        let mut preferred = baseline.clone();
        preferred.phonemes.insert(Sound::P, 16);
        for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
            let mut counts = [(0u64, 0u64); 2];
            for seed in 0..64 {
                for (index, design) in [&baseline, &preferred].into_iter().enumerate() {
                    for root in design.generate(profile, seed, 4096).unwrap().roots {
                        for sound in root.sounds {
                            counts[index].0 += u64::from(sound == Sound::P);
                            counts[index].1 += u64::from(!sound.is_vowel());
                        }
                    }
                }
            }
            // Compare actual consonant proportions with integer cross-products;
            // no per-seed monotonicity or exact corpus quota is assumed.
            assert!(counts[1].0 * counts[0].1 > 3 * counts[0].0 * counts[1].1);
            let mut exhausted = baseline.clone();
            exhausted.phonemes.retain(|s, _| {
                s.is_vowel() || matches!(s, Sound::P | Sound::M | Sound::N | Sound::T)
            });
            exhausted.root_shapes = [(RootShape::Cv, 1)].into_iter().collect();
            let mut weighted = exhausted.clone();
            weighted.phonemes.insert(Sound::P, 16);
            let a = exhausted.generate(profile, 42, 4096).unwrap();
            let b = weighted.generate(profile, 42, 4096).unwrap();
            assert_eq!(
                a.roots
                    .iter()
                    .map(Candidate::spelling)
                    .collect::<BTreeSet<_>>(),
                b.roots.iter().map(Candidate::spelling).collect()
            );
            assert_eq!(
                a.roots
                    .iter()
                    .flat_map(|r| &r.sounds)
                    .filter(|s| **s == Sound::P)
                    .count(),
                5
            );
            assert_ne!(
                a.roots.iter().map(Candidate::spelling).collect::<Vec<_>>(),
                b.roots.iter().map(Candidate::spelling).collect::<Vec<_>>()
            );
        }
    }
    #[test]
    fn insufficient_space_invalid_weights_and_budget_exhaustion_are_errors() {
        let mut d = SoundDesign::all_sounds([(RootShape::Cv, 1)]);
        for w in d.phonemes.values_mut() {
            *w = 16;
        }
        assert!(matches!(
            d.generate(ProfileId::AgglutinativeV1, 42, 19),
            Err(Error::Random(_))
        ));
        d.phonemes.insert(Sound::A, 0);
        assert!(d.candidate_pool().is_err());
        d.phonemes = [(Sound::P, 1), (Sound::A, 1)].into_iter().collect();
        assert_eq!(d.candidate_pool(), Err(Error::InsufficientSpace(1)));
    }
    #[test]
    fn raw_dto_rejects_unknown_null_fraction_and_duplicate_map_keys() {
        let valid = r#"{"schemaVersion":"telysta-sound-design.v1","phonemes":{"P":1,"A":1},"rootShapes":{"CV":1}}"#;
        assert!(serde_json::from_str::<SoundDesign>(valid).is_ok());
        for broken in [
            valid.replace("\"P\":1", "\"P\":1,\"P\":2"),
            valid.replace("\"CV\":1", "\"CV\":1,\"CV\":2"),
            valid.replace("\"P\":1", "\"P\":1.5"),
            valid.replace("\"P\":1", "\"Q\":1"),
            valid.replace("{\"P\":1,\"A\":1}", "null"),
            valid.replace("\"schemaVersion\":", "\"extra\":true,\"schemaVersion\":"),
        ] {
            assert!(
                serde_json::from_str::<SoundDesign>(&broken).is_err(),
                "{broken}"
            );
        }
    }
}
