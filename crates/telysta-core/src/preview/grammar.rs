use super::{
    phonology::{spell, Segment},
    Lexeme, Noun, Predicate, PreviewLanguage, ProfileId,
};
use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Number {
    Singular,
    Plural,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tense {
    Present,
    Past,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Polarity {
    Positive,
    Negative,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeechAct {
    Statement,
    Question,
    Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NounPhrase {
    pub noun: Noun,
    pub number: Number,
}

/// Limited lexical proposition: no referential identity, quantification or
/// context resolution. Subject/object positions are not universal Agent roles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meaning {
    pub subject: NounPhrase,
    pub predicate: Predicate,
    pub object: Option<NounPhrase>,
    pub polarity: Polarity,
    pub tense: Tense,
    pub speech_act: SpeechAct,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpressionGap {
    UnsupportedSpeechAct(SpeechAct),
    ValencyMismatch(Predicate),
    AnimateSubjectRequired(Noun),
    UnknownWord(String),
    MalformedSentence,
    InputTooLong,
    AmbiguousSurface,
}

impl fmt::Display for ExpressionGap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "preview expression gap: {self:?}")
    }
}
impl Error for ExpressionGap {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum MorphKind {
    Root(Lexeme),
    Singular,
    Plural,
    Present,
    Past,
    Negation,
    PolarQuestion,
}

impl MorphKind {
    pub(super) fn exponent(self, language: &PreviewLanguage) -> Vec<Segment> {
        match self {
            Self::Root(lexeme) => language.root(lexeme).to_vec(),
            _ => self
                .grammatical_exponent(language.profile())
                .expect("non-root kind"),
        }
    }

    /// Shared grammatical contribution, independent of roots and RNG. A root
    /// has no exponent here; it must resolve through its lexical identity.
    pub(super) fn grammatical_exponent(self, profile: ProfileId) -> Option<Vec<Segment>> {
        Some(match self {
            Self::Root(_) => return None,
            Self::Singular | Self::Present => vec![],
            Self::Plural => vec![
                Segment::M,
                if profile == ProfileId::IsolatingSvoV1 {
                    Segment::U
                } else {
                    Segment::I
                },
            ],
            Self::Past => vec![Segment::T, Segment::A],
            Self::Negation => vec![Segment::N, Segment::U],
            Self::PolarQuestion => vec![Segment::M, Segment::A],
        })
    }

    fn gloss(self) -> &'static str {
        match self {
            Self::Root(lexeme) => lexeme.gloss(),
            Self::Singular => "SG",
            Self::Plural => "PL",
            Self::Present => "PRS",
            Self::Past => "PST",
            Self::Negation => "NEG",
            Self::PolarQuestion => "Q",
        }
    }
}

/// Ordered occurrences; repeated roots and zero exponents remain distinct.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MorphOccurrence {
    kind: MorphKind,
    segments: Vec<Segment>,
}
impl MorphOccurrence {
    pub fn kind(&self) -> MorphKind {
        self.kind
    }
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WordAnalysis {
    morphs: Vec<MorphOccurrence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    conservative_spelling: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    traces: Vec<super::history::RuleTrace>,
}
impl WordAnalysis {
    pub(super) fn new(language: &PreviewLanguage, kinds: &[MorphKind]) -> Self {
        Self::try_new(language, kinds)
            .expect("private history was validated against every finite paradigm")
    }

    fn try_new(language: &PreviewLanguage, kinds: &[MorphKind]) -> Option<Self> {
        let source: Vec<_> = kinds.iter().map(|kind| kind.exponent(language)).collect();
        let conservative_spelling = (language.spelling_mode
            == super::history::SpellingMode::Conservative)
            .then(|| spell(&source.iter().flatten().copied().collect::<Vec<_>>()));
        let (realized, traces) = super::history::transform(&source, &language.rules).ok()?;
        Some(Self {
            morphs: kinds
                .iter()
                .zip(realized)
                .map(|(kind, segments)| MorphOccurrence {
                    kind: *kind,
                    segments,
                })
                .collect(),
            conservative_spelling,
            traces,
        })
    }
    pub fn traces(&self) -> &[super::history::RuleTrace] {
        &self.traces
    }
    pub fn morphs(&self) -> &[MorphOccurrence] {
        &self.morphs
    }
    pub fn segments(&self) -> Vec<Segment> {
        self.morphs
            .iter()
            .flat_map(|m| m.segments.iter().copied())
            .collect()
    }
    pub fn surface(&self) -> String {
        self.conservative_spelling
            .clone()
            .unwrap_or_else(|| spell(&self.segments()))
    }
    fn segmentation(&self) -> String {
        self.morphs
            .iter()
            .map(|m| {
                if m.segments.is_empty() {
                    "Ø".to_owned()
                } else {
                    spell(&m.segments)
                }
            })
            .collect::<Vec<_>>()
            .join("-")
    }
    fn gloss(&self) -> String {
        self.morphs
            .iter()
            .map(|m| m.kind.gloss())
            .collect::<Vec<_>>()
            .join("-")
    }
}

/// Generated report only: cannot be deserialized into authoritative state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Utterance {
    schema_version: &'static str,
    profile: &'static str,
    preview_sha256: String,
    meaning: Meaning,
    words: Vec<WordAnalysis>,
}
impl Utterance {
    pub fn profile(&self) -> &'static str {
        self.profile
    }
    pub fn meaning(&self) -> &Meaning {
        &self.meaning
    }
    pub fn words(&self) -> &[WordAnalysis] {
        &self.words
    }
    pub fn preview_sha256(&self) -> &str {
        &self.preview_sha256
    }
    pub fn surface(&self) -> String {
        self.words
            .iter()
            .map(WordAnalysis::surface)
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn phonemic(&self) -> String {
        self.words
            .iter()
            .map(|w| spell(&w.segments()))
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn segmentation(&self) -> String {
        self.words
            .iter()
            .map(WordAnalysis::segmentation)
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn gloss(&self) -> String {
        self.words
            .iter()
            .map(WordAnalysis::gloss)
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn noun_word(language: &PreviewLanguage, phrase: NounPhrase) -> WordAnalysis {
    WordAnalysis::new(
        language,
        &[
            MorphKind::Root(Lexeme::Noun(phrase.noun)),
            match phrase.number {
                Number::Singular => MorphKind::Singular,
                Number::Plural => MorphKind::Plural,
            },
        ],
    )
}
fn verb_word(language: &PreviewLanguage, predicate: Predicate, tense: Tense) -> WordAnalysis {
    WordAnalysis::new(
        language,
        &[
            MorphKind::Root(Lexeme::Predicate(predicate)),
            match tense {
                Tense::Present => MorphKind::Present,
                Tense::Past => MorphKind::Past,
            },
        ],
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ParsedWord {
    Noun(NounPhrase),
    Verb(Predicate, Tense),
    Negation,
}

impl PreviewLanguage {
    /// Actual complete noun-phrase words for read-only dictionary projections.
    pub fn noun_phrase_analysis(&self, phrase: NounPhrase) -> Vec<WordAnalysis> {
        noun_phrase_words(self, phrase)
    }
    fn realize_isolating(&self, meaning: &Meaning) -> Result<Utterance, ExpressionGap> {
        let mut words = noun_phrase_words(self, meaning.subject);
        words.extend(isolating_verb_phrase(
            self,
            meaning.predicate,
            meaning.tense,
            meaning.polarity,
        ));
        if let Some(object) = meaning.object {
            words.extend(noun_phrase_words(self, object));
        }
        Ok(Utterance {
            schema_version: if self.generation().is_some() {
                "telysta-preview-utterance.v3"
            } else {
                "telysta-preview-utterance.v2"
            },
            profile: self.profile().as_str(),
            preview_sha256: self.fingerprint(),
            meaning: meaning.clone(),
            words,
        })
    }

    fn analyze_isolating(&self, surface: &str) -> Result<Utterance, ExpressionGap> {
        if surface.len() > 256 {
            return Err(ExpressionGap::InputTooLong);
        }
        let tokens: Vec<_> = surface.split_whitespace().collect();
        if !(2..=7).contains(&tokens.len()) {
            return Err(ExpressionGap::MalformedSentence);
        }
        let plural = WordAnalysis::new(self, &[MorphKind::Plural]).surface();
        let past = WordAnalysis::new(self, &[MorphKind::Past]).surface();
        let negative = WordAnalysis::new(self, &[MorphKind::Negation]).surface();
        let noun_forms: Vec<_> = Noun::ALL
            .into_iter()
            .flat_map(|noun| {
                [Number::Singular, Number::Plural]
                    .into_iter()
                    .map(move |number| {
                        let phrase = NounPhrase { noun, number };
                        (
                            phrase,
                            noun_phrase_words(self, phrase)
                                .iter()
                                .map(WordAnalysis::surface)
                                .collect::<Vec<_>>(),
                        )
                    })
            })
            .collect();
        let verbs: Vec<_> = Predicate::ALL
            .into_iter()
            .map(|predicate| {
                (
                    predicate,
                    WordAnalysis::new(self, &[MorphKind::Root(Lexeme::Predicate(predicate))])
                        .surface(),
                )
            })
            .collect();
        // Classify real words before parsing slots; surface homophony retains
        // all category candidates. No target Meaning enters this parser.
        for token in &tokens {
            if ![&plural, &past, &negative]
                .iter()
                .any(|s| s.as_str() == *token)
                && !noun_forms
                    .iter()
                    .any(|(_, words)| words.iter().any(|w| w == token))
                && !verbs.iter().any(|(_, word)| word == token)
            {
                return Err(ExpressionGap::UnknownWord((*token).into()));
            }
        }
        let noun_paths = |at: usize| -> Vec<(NounPhrase, usize)> {
            noun_forms
                .iter()
                .filter_map(|(phrase, words)| {
                    let end = at + words.len();
                    (end <= tokens.len() && tokens[at..end].iter().zip(words).all(|(a, b)| *a == b))
                        .then_some((*phrase, end))
                })
                .collect()
        };
        let mut found: Option<Meaning> = None;
        let mut first_gap = None;
        for (subject, after_subject) in noun_paths(0) {
            let mut tense_paths = vec![(Tense::Present, after_subject)];
            if tokens.get(after_subject).is_some_and(|t| *t == past) {
                tense_paths.push((Tense::Past, after_subject + 1));
            }
            for (tense, after_tense) in tense_paths {
                let mut polarity_paths = vec![(Polarity::Positive, after_tense)];
                if tokens.get(after_tense).is_some_and(|t| *t == negative) {
                    polarity_paths.push((Polarity::Negative, after_tense + 1));
                }
                for (polarity, verb_at) in polarity_paths {
                    for (predicate, word) in &verbs {
                        if tokens.get(verb_at).is_none_or(|t| *t != word) {
                            continue;
                        }
                        let after_verb = verb_at + 1;
                        let objects = if after_verb == tokens.len() {
                            vec![(None, after_verb)]
                        } else {
                            noun_paths(after_verb)
                                .into_iter()
                                .map(|(p, end)| (Some(p), end))
                                .collect()
                        };
                        for (object, end) in objects {
                            if end != tokens.len() {
                                continue;
                            }
                            let meaning = Meaning {
                                subject,
                                predicate: *predicate,
                                object,
                                polarity,
                                tense,
                                speech_act: SpeechAct::Statement,
                            };
                            if let Err(gap) = validate_meaning(&meaning) {
                                first_gap.get_or_insert(gap);
                                continue;
                            }
                            if let Some(prior) = &found {
                                if prior != &meaning {
                                    return Err(ExpressionGap::AmbiguousSurface);
                                }
                            } else {
                                found = Some(meaning);
                            }
                        }
                    }
                }
            }
        }
        self.realize(&found.ok_or_else(|| first_gap.unwrap_or(ExpressionGap::MalformedSentence))?)
    }

    pub fn realize(&self, meaning: &Meaning) -> Result<Utterance, ExpressionGap> {
        validate_meaning(meaning)?;
        if self.profile() == ProfileId::IsolatingSvoV1 {
            return self.realize_isolating(meaning);
        }
        let mut words = vec![noun_word(self, meaning.subject)];
        if let Some(object) = meaning.object {
            words.push(noun_word(self, object));
        }
        if meaning.polarity == Polarity::Negative {
            words.push(WordAnalysis::new(self, &[MorphKind::Negation]));
        }
        words.push(verb_word(self, meaning.predicate, meaning.tense));
        Ok(Utterance {
            schema_version: if self.generation().is_some() {
                "telysta-preview-utterance.v3"
            } else if self.rules.is_empty()
                && self.spelling_mode == super::history::SpellingMode::Phonemic
            {
                "telysta-preview-utterance.v1"
            } else {
                "telysta-preview-utterance.v2"
            },
            profile: self.profile().as_str(),
            preview_sha256: self.fingerprint(),
            meaning: meaning.clone(),
            words,
        })
    }

    fn polar_question_word(&self) -> Result<WordAnalysis, ExpressionGap> {
        WordAnalysis::try_new(self, &[MorphKind::PolarQuestion])
            .ok_or(ExpressionGap::UnsupportedSpeechAct(SpeechAct::Question))
    }

    fn finish_polar_question(mut clause: Utterance, marker: WordAnalysis) -> Utterance {
        clause.schema_version = "telysta-preview-utterance.v4";
        clause.meaning.speech_act = SpeechAct::Question;
        clause.words.push(marker);
        clause
    }

    /// Opt-in preview convention: a standalone final particle asks whether
    /// the complete clause holds, including any clause negation.
    pub fn realize_with_polar_questions(
        &self,
        meaning: &Meaning,
    ) -> Result<Utterance, ExpressionGap> {
        if meaning.speech_act != SpeechAct::Question {
            return self.realize(meaning);
        }
        let mut proposition = meaning.clone();
        proposition.speech_act = SpeechAct::Statement;
        let clause = self.realize(&proposition)?;
        Ok(Self::finish_polar_question(
            clause,
            self.polar_question_word()?,
        ))
    }

    /// Analyze both clause readings when the surface contains a final marker.
    /// The requested generation meaning never participates in this decision.
    pub fn analyze_with_polar_questions(&self, surface: &str) -> Result<Utterance, ExpressionGap> {
        if surface.len() > 256 {
            return Err(ExpressionGap::InputTooLong);
        }
        let statement = self.analyze(surface);
        let Some((clause, final_word)) = surface.trim().rsplit_once(char::is_whitespace) else {
            return statement;
        };
        let Ok(marker) = self.polar_question_word() else {
            return statement;
        };
        if final_word != marker.surface() {
            return statement;
        }
        match (statement, self.analyze(clause)) {
            (Ok(_), Ok(_)) | (_, Err(ExpressionGap::AmbiguousSurface)) => {
                Err(ExpressionGap::AmbiguousSurface)
            }
            (Ok(statement), Err(_)) => Ok(statement),
            (Err(ExpressionGap::AmbiguousSurface), _) => Err(ExpressionGap::AmbiguousSurface),
            (Err(_), question) => {
                question.map(|clause| Self::finish_polar_question(clause, marker))
            }
        }
    }

    /// Recognize the actual surface using the profile lexicon and slot grammar.
    /// No caller-supplied target Meaning or generation history is consulted.
    /// Whitespace is normalized; spelling is otherwise exact lowercase ASCII.
    pub fn analyze(&self, surface: &str) -> Result<Utterance, ExpressionGap> {
        if self.profile() == ProfileId::IsolatingSvoV1 {
            return self.analyze_isolating(surface);
        }
        if surface.len() > 256 {
            return Err(ExpressionGap::InputTooLong);
        }
        let tokens: Vec<_> = surface.split_whitespace().collect();
        if !(2..=4).contains(&tokens.len()) {
            return Err(ExpressionGap::MalformedSentence);
        }
        let words = tokens
            .iter()
            .map(|token| self.parse_word(token))
            .collect::<Result<Vec<_>, _>>()?;
        use ParsedWord::*;
        let mut middles = Vec::new();
        match words.len() {
            2 => middles.push((None, Polarity::Positive)),
            3 => {
                for mid in &words[1] {
                    match mid {
                        Noun(n) => middles.push((Some(*n), Polarity::Positive)),
                        Negation => middles.push((None, Polarity::Negative)),
                        _ => {}
                    }
                }
            }
            4 => {
                if words[2].contains(&Negation) {
                    for mid in &words[1] {
                        if let Noun(n) = mid {
                            middles.push((Some(*n), Polarity::Negative));
                        }
                    }
                }
            }
            _ => unreachable!("bounded token count"),
        }
        let mut found: Option<Meaning> = None;
        let mut first_gap = None;
        for subject in &words[0] {
            let Noun(subject) = subject else { continue };
            for verb in words.last().expect("at least two tokens") {
                let Verb(predicate, tense) = verb else {
                    continue;
                };
                for (object, polarity) in &middles {
                    let meaning = Meaning {
                        subject: *subject,
                        object: *object,
                        predicate: *predicate,
                        tense: *tense,
                        polarity: *polarity,
                        speech_act: SpeechAct::Statement,
                    };
                    if let Err(gap) = validate_meaning(&meaning) {
                        first_gap.get_or_insert(gap);
                        continue;
                    }
                    if let Some(previous) = &found {
                        if previous != &meaning {
                            return Err(ExpressionGap::AmbiguousSurface);
                        }
                    } else {
                        found = Some(meaning);
                    }
                }
            }
        }
        self.realize(&found.ok_or_else(|| first_gap.unwrap_or(ExpressionGap::MalformedSentence))?)
    }

    fn parse_word(&self, token: &str) -> Result<Vec<ParsedWord>, ExpressionGap> {
        let mut candidates = Vec::new();
        if token == WordAnalysis::new(self, &[MorphKind::Negation]).surface() {
            candidates.push(ParsedWord::Negation);
        }
        for noun in Noun::ALL {
            for number in [Number::Singular, Number::Plural] {
                let phrase = NounPhrase { noun, number };
                if token == noun_word(self, phrase).surface() {
                    candidates.push(ParsedWord::Noun(phrase));
                }
            }
        }
        for predicate in Predicate::ALL {
            for tense in [Tense::Present, Tense::Past] {
                if token == verb_word(self, predicate, tense).surface() {
                    candidates.push(ParsedWord::Verb(predicate, tense));
                }
            }
        }
        if candidates.is_empty() {
            Err(ExpressionGap::UnknownWord(token.to_owned()))
        } else {
            Ok(candidates)
        }
    }
}

pub(super) fn noun_phrase_words(
    language: &PreviewLanguage,
    phrase: NounPhrase,
) -> Vec<WordAnalysis> {
    super::history::paradigm_word_specs(
        language.profile(),
        &[
            MorphKind::Root(Lexeme::Noun(phrase.noun)),
            if phrase.number == Number::Singular {
                MorphKind::Singular
            } else {
                MorphKind::Plural
            },
        ],
    )
    .iter()
    .map(|kinds| WordAnalysis::new(language, kinds))
    .collect()
}

fn isolating_verb_phrase(
    language: &PreviewLanguage,
    predicate: Predicate,
    tense: Tense,
    polarity: Polarity,
) -> Vec<WordAnalysis> {
    let mut words = vec![];
    if tense == Tense::Past {
        words.push(WordAnalysis::new(language, &[MorphKind::Past]));
    }
    if polarity == Polarity::Negative {
        words.push(WordAnalysis::new(language, &[MorphKind::Negation]));
    }
    let mut verb = vec![MorphKind::Root(Lexeme::Predicate(predicate))];
    if tense == Tense::Present {
        verb.push(MorphKind::Present);
    }
    words.push(WordAnalysis::new(language, &verb));
    words
}

fn validate_meaning(meaning: &Meaning) -> Result<(), ExpressionGap> {
    if meaning.speech_act != SpeechAct::Statement {
        return Err(ExpressionGap::UnsupportedSpeechAct(meaning.speech_act));
    }
    if meaning.predicate.is_transitive() != meaning.object.is_some() {
        return Err(ExpressionGap::ValencyMismatch(meaning.predicate));
    }
    if !meaning.subject.noun.is_animate() {
        return Err(ExpressionGap::AnimateSubjectRequired(meaning.subject.noun));
    }
    Ok(())
}

pub(super) fn paradigm_manual(language: &PreviewLanguage) -> String {
    if language.profile() == ProfileId::IsolatingSvoV1 {
        return isolating_paradigm_manual(language);
    }
    let mut text = "| 范式 | 形式 | 分段 | IGT |\n|---|---|---|---|\n".to_owned();
    for number in [Number::Singular, Number::Plural] {
        let word = noun_word(
            language,
            NounPhrase {
                noun: Noun::Person,
                number,
            },
        );
        text.push_str(&format!(
            "| person {number:?} | {} | {} | {} |\n",
            word.surface(),
            word.segmentation(),
            word.gloss()
        ));
    }
    for tense in [Tense::Present, Tense::Past] {
        let word = verb_word(language, Predicate::See, tense);
        text.push_str(&format!(
            "| see {tense:?} | {} | {} | {} |\n",
            word.surface(),
            word.segmentation(),
            word.gloss()
        ));
    }
    let neg = WordAnalysis::new(language, &[MorphKind::Negation]);
    text.push_str(&format!(
        "| 整句否定粒子 | {} | {} | {} |\n",
        neg.surface(),
        neg.segmentation(),
        neg.gloss()
    ));
    text
}

fn isolating_paradigm_manual(language: &PreviewLanguage) -> String {
    let mut text =
        "| 范式 | 形式（空格为真实词界） | 当前读音 | 分段 | IGT |\n|---|---|---|---|---|\n"
            .to_owned();
    let row = |label: String, words: Vec<WordAnalysis>| {
        format!(
            "| {label} | {} | /{}/ | {} | {} |\n",
            words
                .iter()
                .map(WordAnalysis::surface)
                .collect::<Vec<_>>()
                .join(" "),
            words
                .iter()
                .map(|word| super::phonology::spell(&word.segments()))
                .collect::<Vec<_>>()
                .join(" "),
            words
                .iter()
                .map(WordAnalysis::segmentation)
                .collect::<Vec<_>>()
                .join(" "),
            words
                .iter()
                .map(WordAnalysis::gloss)
                .collect::<Vec<_>>()
                .join(" ")
        )
    };
    for noun in Noun::ALL {
        for number in [Number::Singular, Number::Plural] {
            text.push_str(&row(
                format!("{} {number:?}", noun.gloss()),
                noun_phrase_words(language, NounPhrase { noun, number }),
            ));
        }
    }
    for predicate in Predicate::ALL {
        for tense in [Tense::Present, Tense::Past] {
            for polarity in [Polarity::Positive, Polarity::Negative] {
                text.push_str(&row(
                    format!("{} {tense:?} {polarity:?}", predicate.gloss()),
                    isolating_verb_phrase(language, predicate, tense, polarity),
                ));
            }
        }
    }
    text.push_str("\n谓词短语表未附主宾语；及物词的宾语在 V 后。每个名词短语仅一次数贡献、每个谓词短语仅一次时态贡献；SG/PRS 零贡献附在词根，PL/PST 独立粒子不与其重复。\n");
    text
}
