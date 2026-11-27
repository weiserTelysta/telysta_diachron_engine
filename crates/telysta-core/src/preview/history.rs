//! Ordered author-selected word-domain transformations; no social causation,
//! persistence or project replay. Each stage matches its unmodified input.
use super::{
    phonology::{spell, Backness, Features, Height, Manner, Place, Segment},
    IdentityReport, Lexeme, MorphKind, Noun, Number, Predicate, PreviewLanguage, Tense, Utterance,
    WordAnalysis,
};
use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};

pub const HISTORY_SCHEMA: &str = "telysta-preview-history.v1";
pub const MAX_RULES: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellingMode {
    Phonemic,
    Conservative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum FeatureClass {
    Any,
    Vowel,
    VoicelessStop,
    AlveolarFricative,
    HighFrontVowel,
}
impl FeatureClass {
    fn matches(self, segment: Segment) -> bool {
        match self {
            Self::Any => true,
            Self::Vowel => matches!(segment.features(), Features::Vowel { .. }),
            Self::VoicelessStop => matches!(
                segment.features(),
                Features::Consonant {
                    manner: Manner::Stop,
                    voiced: false,
                    ..
                }
            ),
            Self::AlveolarFricative => matches!(
                segment.features(),
                Features::Consonant {
                    place: Place::Alveolar,
                    manner: Manner::Fricative,
                    ..
                }
            ),
            Self::HighFrontVowel => matches!(
                segment.features(),
                Features::Vowel {
                    height: Height::High,
                    backness: Backness::Front,
                    ..
                }
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Context {
    Any,
    Vowel,
    Consonant,
    WordBoundary,
}
impl Context {
    fn matches(self, adjacent: Option<Segment>) -> bool {
        match self {
            Self::Any => true,
            Self::WordBoundary => adjacent.is_none(),
            Self::Vowel => adjacent.is_some_and(|s| matches!(s.features(), Features::Vowel { .. })),
            Self::Consonant => {
                adjacent.is_some_and(|s| matches!(s.features(), Features::Consonant { .. }))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Effect {
    VoiceStop,
    Replace(Segment),
    Delete,
}

/// The rule is immutable after validation; all v1 rules are creative choices.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundRule {
    schema_version: &'static str,
    id: String,
    target: FeatureClass,
    left: Context,
    right: Context,
    effect: Effect,
    evidence_class: &'static str,
    provenance: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryError {
    InvalidRule,
    TooManyRules,
    InvalidWord { rule_id: String },
    UnsupportedSegment { rule_id: String, segment: Segment },
}
impl fmt::Display for HistoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "preview history error: {self:?}")
    }
}
impl Error for HistoryError {}

impl SoundRule {
    pub fn new(
        id: &str,
        target: FeatureClass,
        left: Context,
        right: Context,
        effect: Effect,
        provenance: &str,
    ) -> Result<Self, HistoryError> {
        if id.is_empty()
            || id.len() > 64
            || !id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
            || provenance.trim().is_empty()
            || provenance.len() > 512
            || (effect == Effect::VoiceStop && target != FeatureClass::VoicelessStop)
        {
            return Err(HistoryError::InvalidRule);
        }
        Ok(Self {
            schema_version: "telysta-preview-sound-rule.v1",
            id: id.to_owned(),
            target,
            left,
            right,
            effect,
            evidence_class: "creativePreference",
            provenance: provenance.to_owned(),
        })
    }
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Snapshot matching avoids accidental left-to-right feeding within a step.
    fn apply(
        &self,
        input: &[LocatedSegment],
    ) -> Result<(Vec<LocatedSegment>, RuleTrace), HistoryError> {
        let mut output = Vec::new();
        let mut effects = Vec::new();
        for (i, item) in input.iter().enumerate() {
            let matched = self.target.matches(item.segment)
                && self
                    .left
                    .matches(i.checked_sub(1).map(|j| input[j].segment))
                && self.right.matches(input.get(i + 1).map(|s| s.segment));
            let replacement = if matched {
                match self.effect {
                    Effect::Delete => None,
                    Effect::Replace(s) => Some(s),
                    Effect::VoiceStop => Some(match item.segment.features() {
                        Features::Consonant {
                            place: Place::Labial,
                            ..
                        } => Segment::B,
                        Features::Consonant {
                            place: Place::Alveolar,
                            ..
                        } => Segment::D,
                        Features::Consonant {
                            place: Place::Velar,
                            ..
                        } => Segment::G,
                        _ => unreachable!("validated target is a voiceless stop"),
                    }),
                }
            } else {
                Some(item.segment)
            };
            if replacement != Some(item.segment) {
                effects.push(SegmentEffect {
                    input_index: i,
                    morph_index: item.morph_index,
                    source_offset: item.source_offset,
                    from: item.segment,
                    to: replacement,
                });
            }
            if let Some(segment) = replacement {
                output.push(LocatedSegment { segment, ..*item });
            }
        }
        if output.is_empty()
            || !output
                .iter()
                .any(|s| matches!(s.segment.features(), Features::Vowel { .. }))
        {
            return Err(HistoryError::InvalidWord {
                rule_id: self.id.clone(),
            });
        }
        let trace = RuleTrace {
            rule_id: self.id.clone(),
            before: input.iter().map(|s| s.segment).collect(),
            after: output.iter().map(|s| s.segment).collect(),
            effects,
        };
        Ok((output, trace))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuiltinChange {
    IntervocalicVoicing,
    FinalFrontVowelLoss,
    SibilantStopMerger,
}
impl BuiltinChange {
    pub fn rule(self) -> SoundRule {
        use Context::*;
        use FeatureClass::{AlveolarFricative, HighFrontVowel, VoicelessStop};
        let (id, target, left, right, effect, note) = match self {
            Self::IntervocalicVoicing => (
                "intervocalic-voicing-v1",
                VoicelessStop,
                Vowel,
                Vowel,
                Effect::VoiceStop,
                "作者选择：词内元音间清塞音浊化，跨词素边界；非自然度预测或校准模型。",
            ),
            Self::FinalFrontVowelLoss => (
                "final-front-vowel-loss-v1",
                HighFrontVowel,
                Any,
                WordBoundary,
                Effect::Delete,
                "作者选择：词末前高元音删除；不删除后高元音，不跨词界，不含自动修复。",
            ),
            Self::SibilantStopMerger => (
                "sibilant-stop-merger-v1",
                AlveolarFricative,
                Any,
                Any,
                Effect::Replace(Segment::T),
                "作者选择：齿龈擦音变为 t，可造成同音合流；不合并词项身份。",
            ),
        };
        SoundRule::new(id, target, left, right, effect, note).expect("valid built-in rule")
    }
}

#[derive(Debug, Clone, Copy)]
struct LocatedSegment {
    segment: Segment,
    morph_index: usize,
    source_offset: usize,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentEffect {
    pub input_index: usize,
    pub morph_index: usize,
    pub source_offset: usize,
    pub from: Segment,
    pub to: Option<Segment>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleTrace {
    pub rule_id: String,
    pub before: Vec<Segment>,
    pub after: Vec<Segment>,
    pub effects: Vec<SegmentEffect>,
}

pub(super) fn transform(
    morphs: &[Vec<Segment>],
    rules: &[SoundRule],
) -> Result<(Vec<Vec<Segment>>, Vec<RuleTrace>), HistoryError> {
    let mut located: Vec<_> = morphs
        .iter()
        .enumerate()
        .flat_map(|(morph_index, segments)| {
            segments
                .iter()
                .enumerate()
                .map(move |(source_offset, segment)| LocatedSegment {
                    segment: *segment,
                    morph_index,
                    source_offset,
                })
        })
        .collect();
    let mut traces = Vec::new();
    for rule in rules {
        let (result, trace) = rule.apply(&located)?;
        located = result;
        traces.push(trace);
    }
    let mut result = vec![Vec::new(); morphs.len()];
    for s in located {
        result[s.morph_index].push(s.segment);
    }
    Ok((result, traces))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct HistoryIdentity<'a> {
    pub schema_version: &'static str,
    pub ancestor: IdentityReport,
    pub rules: &'a [SoundRule],
    pub spelling_mode: SpellingMode,
}

impl PreviewLanguage {
    pub fn rules(&self) -> &[SoundRule] {
        &self.rules
    }
    pub fn spelling_mode(&self) -> SpellingMode {
        self.spelling_mode
    }
    pub fn ancestor(&self) -> Self {
        // Rebuilding from profile/seed alone would silently discard configured
        // roots. This pure kernel already owns the validated ancestral roots.
        let mut ancestor = self.clone();
        ancestor.rules.clear();
        ancestor.spelling_mode = SpellingMode::Phonemic;
        ancestor
    }

    /// Validate every surface-bearing paradigm before returning a new value.
    /// Failure cannot partially change the caller, even after earlier stages.
    pub fn evolve(
        &self,
        append: &[SoundRule],
        spelling_mode: SpellingMode,
    ) -> Result<Self, HistoryError> {
        if self.rules.len() + append.len() > MAX_RULES {
            return Err(HistoryError::TooManyRules);
        }
        // A rule definition belongs to the language's explicit segment domain
        // even when its environment happens not to match. Keep v1/v2 proofs
        // complete; only configured roots enable the new sixteen-sound domain.
        if self.generation().is_none() {
            for rule in append {
                if let Effect::Replace(segment) = rule.effect {
                    if !Segment::ALL.contains(&segment) {
                        return Err(HistoryError::UnsupportedSegment {
                            rule_id: rule.id.clone(),
                            segment,
                        });
                    }
                }
            }
        }
        let mut candidate = self.clone();
        candidate.rules.extend_from_slice(append);
        candidate.spelling_mode = spelling_mode;
        for kinds in paradigm_kinds() {
            for kinds in paradigm_word_specs(candidate.profile(), &kinds) {
                let source: Vec<_> = kinds.iter().map(|kind| kind.exponent(&candidate)).collect();
                transform(&source, &candidate.rules)?;
            }
        }
        Ok(candidate)
    }
    pub fn pronunciation(&self, lexeme: Lexeme) -> Vec<Segment> {
        self.root_word(lexeme).segments()
    }
    /// Pure lexical-root projection with actual typed phones and rule effects.
    /// Inflected sentence words remain separate grammar-derived occurrences.
    pub fn lexeme_analysis(&self, lexeme: Lexeme) -> WordAnalysis {
        self.root_word(lexeme)
    }
    pub(super) fn root_word(&self, lexeme: Lexeme) -> WordAnalysis {
        WordAnalysis::new(self, &[MorphKind::Root(lexeme)])
    }

    pub(super) fn paradigm_inventory(&self) -> Vec<Segment> {
        paradigm_kinds()
            .iter()
            .flat_map(|kinds| paradigm_word_specs(self.profile(), kinds))
            .flat_map(|kinds| WordAnalysis::new(self, &kinds).segments())
            .collect()
    }

    pub(super) fn history_manual(&self, examples: &[Utterance]) -> String {
        if self.rules.is_empty() && self.spelling_mode == SpellingMode::Phonemic {
            return String::new();
        }
        let mut text = format!("\n## 作者指定变化链\n\n历史报告：`{HISTORY_SCHEMA}`；拼写模式：`{:?}`。顺序是执行顺序，不代表真实年代或社会传播。每条规则在本阶段输入上同时匹配，仅词内，可跨词素边界；不跨词界。\n\n", self.spelling_mode);
        for (i, rule) in self.rules.iter().enumerate() {
            text.push_str(&format!(
                "{}. `{}`：`{:?}` → `{:?}` / `{:?}` __ `{:?}`；{}\n",
                i + 1,
                rule.id,
                rule.target,
                rule.effect,
                rule.left,
                rule.right,
                rule.provenance
            ));
        }
        text.push_str("\n删除保留词项与词素贡献；每词必须保留元音。后继允许产生闭音节，未补造修复音。保守拼写保留祖语字形；分段和注释描述当前读音。范围外与同音歧义明确拒绝。\n\n| 词项 | 祖语 | 当前拼写 | 当前读音 |\n|---|---|---|---|\n");
        let ancestor = self.ancestor();
        for lexeme in self.roots.keys() {
            text.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                lexeme.gloss(),
                ancestor.spelling(*lexeme),
                self.spelling(*lexeme),
                spell(&self.pronunciation(*lexeme))
            ));
        }
        for u in examples {
            text.push_str(&format!("\n例句：{} /{}/\n", u.surface(), u.phonemic()));
            for (w, word) in u.words().iter().enumerate() {
                for (stage, trace) in word.traces().iter().enumerate() {
                    text.push_str(&format!(
                        "- 词 {}，阶段 {} `{}`：{} → {}（{} 处）；",
                        w + 1,
                        stage + 1,
                        trace.rule_id,
                        spell(&trace.before),
                        spell(&trace.after),
                        trace.effects.len()
                    ));
                    for effect in &trace.effects {
                        text.push_str(&format!(
                            " 词素 {} 原音段位置 {}：{}→{}；",
                            effect.morph_index + 1,
                            effect.source_offset + 1,
                            effect.from.symbol(),
                            effect.to.map_or("Ø", Segment::symbol)
                        ));
                    }
                    text.push('\n');
                }
            }
        }
        text
    }
}

pub(super) fn paradigm_kinds() -> Vec<Vec<MorphKind>> {
    let mut result = Vec::new();
    for noun in Noun::ALL {
        for number in [Number::Singular, Number::Plural] {
            result.push(vec![
                MorphKind::Root(Lexeme::Noun(noun)),
                match number {
                    Number::Singular => MorphKind::Singular,
                    Number::Plural => MorphKind::Plural,
                },
            ]);
        }
    }
    for p in Predicate::ALL {
        for tense in [Tense::Present, Tense::Past] {
            result.push(vec![
                MorphKind::Root(Lexeme::Predicate(p)),
                match tense {
                    Tense::Present => MorphKind::Present,
                    Tense::Past => MorphKind::Past,
                },
            ]);
        }
    }
    result.push(vec![MorphKind::Negation]);
    result
}

/// Abstract paradigm slots can be multiple real phonological words. This is
/// shared by realization, history validation, documentation and materialization.
pub(super) fn paradigm_word_specs(
    profile: super::ProfileId,
    slot: &[MorphKind],
) -> Vec<Vec<MorphKind>> {
    if profile == super::ProfileId::IsolatingSvoV1 {
        match slot {
            [root @ MorphKind::Root(Lexeme::Noun(_)), MorphKind::Plural] => {
                return vec![vec![*root], vec![MorphKind::Plural]];
            }
            [root @ MorphKind::Root(Lexeme::Predicate(_)), MorphKind::Past] => {
                return vec![vec![MorphKind::Past], vec![*root]];
            }
            _ => {}
        }
    }
    vec![slot.to_vec()]
}
