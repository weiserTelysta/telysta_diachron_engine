//! ADR-017 pure lexical kernel. This value has no Deserialize/import path and
//! grants no finite-project authority. The future transaction must establish
//! formation-point reachability and project-global ID reservations. Old preview
//! and saved v1-v4 paths do not use this layer implicitly.
mod model;
mod query;
pub mod reference;
mod report;
#[cfg(test)]
mod tests;
use super::{
    grammar,
    history::*,
    phonology::{spell, Segment},
    *,
};
use crate::{
    finite::{FiniteLexemeId, LanguageId},
    identity::{EntityId, EntityKind},
};
pub use model::*;
use model::{invalid, BirthWord, Entry, Forms, Result};
pub use report::{IndependentReading, LexicalReport, REPORT_SCHEMA};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexicalLanguage {
    language_id: LanguageId,
    base: PreviewLanguage,
    // Derived once per unchanged bootstrap component. Private, never imported,
    // not an identity input, and rebuilt whenever the bootstrap value changes.
    bootstrap_proof: Arc<super::proof::MaterializationProof>,
    activated: FormationPoint,
    entries: BTreeMap<LexemeId, Entry>,
    senses: BTreeMap<SenseId, SenseRecord>,
    fingerprint: String,
}

impl LexicalLanguage {
    /// Component access for the finite aggregate. This is not the active
    /// lexical generation/analysis relation.
    pub(crate) fn bootstrap(&self) -> &PreviewLanguage {
        &self.base
    }
    pub(crate) fn bootstrap_materialization(&self) -> &super::proof::MaterializationProof {
        &self.bootstrap_proof
    }
    /// Pure construction under a declared context. Formal integration must
    /// supply a context taken from the actual accepted parent/selected branch.
    pub fn enable(
        language_id: LanguageId,
        base: PreviewLanguage,
        at: FormationPoint,
    ) -> Result<Self> {
        validate_history(base.rules())?;
        let bootstrap_proof = Arc::new(
            base.materialization_proof()
                .map_err(|e| invalid(e.to_string()))?,
        );
        let mut language = Self {
            language_id,
            base,
            bootstrap_proof,
            activated: at,
            entries: BTreeMap::new(),
            senses: BTreeMap::new(),
            fingerprint: String::new(),
        };
        language.refresh_fingerprint();
        Ok(language)
    }
    pub fn language_id(&self) -> &LanguageId {
        &self.language_id
    }
    pub fn profile(&self) -> ProfileId {
        self.base.profile()
    }
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
    pub fn senses(&self) -> impl Iterator<Item = &SenseRecord> {
        self.senses.values()
    }
    pub fn noun(&self, noun: Noun) -> SenseRef {
        SenseRef::Builtin {
            id: self.builtin(Lexeme::Noun(noun)),
        }
    }
    pub fn predicate(&self, predicate: Predicate) -> PredicateRef {
        PredicateRef(self.builtin(Lexeme::Predicate(predicate)))
    }
    pub fn noun_owner(&self, noun: Noun) -> LexemeRef {
        LexemeRef::Builtin {
            id: self.builtin(Lexeme::Noun(noun)),
        }
    }
    pub fn adapt_meaning(&self, meaning: &Meaning) -> LexicalMeaning {
        let phrase = |p: NounPhrase| LexicalNounPhrase {
            nominal: NominalExpr::Sense {
                sense: self.noun(p.noun),
            },
            number: p.number,
        };
        LexicalMeaning {
            subject: phrase(meaning.subject),
            predicate: self.predicate(meaning.predicate),
            object: meaning.object.map(phrase),
            polarity: meaning.polarity,
            tense: meaning.tense,
            speech_act: meaning.speech_act,
        }
    }
    fn builtin(&self, lexeme: Lexeme) -> FiniteLexemeId {
        FiniteLexemeId::new(self.language_id.clone(), self.profile(), lexeme)
    }
    fn validate_builtin(&self, id: &FiniteLexemeId) -> Result<Lexeme> {
        if id.language_id() != &self.language_id || id.profile() != self.profile().as_str() {
            return Err(LexicalError::ForeignReference);
        }
        Ok(id.lexeme())
    }
    fn resolve_predicate(&self, id: &PredicateRef) -> Result<Predicate> {
        match self.validate_builtin(&id.0)? {
            Lexeme::Predicate(p) => Ok(p),
            _ => Err(LexicalError::PredicateRequired),
        }
    }
    fn sense_info(&self, sense: &SenseRef) -> Result<(LexemeRef, bool)> {
        match sense {
            SenseRef::Builtin { id } => match self.validate_builtin(id)? {
                Lexeme::Noun(n) => Ok((LexemeRef::Builtin { id: id.clone() }, n.is_animate())),
                _ => Err(LexicalError::NounRequired),
            },
            SenseRef::Authored { id } => {
                if id.language_id() != &self.language_id {
                    return Err(LexicalError::ForeignReference);
                }
                let record = self
                    .senses
                    .get(id)
                    .ok_or_else(|| LexicalError::SenseUnavailableAtHead(sense.clone()))?;
                Ok((record.owner.clone(), record.animate))
            }
        }
    }
    fn owner_depth(&self, owner: &LexemeRef) -> Result<usize> {
        match owner {
            LexemeRef::Builtin { id } => match self.validate_builtin(id)? {
                Lexeme::Noun(_) => Ok(0),
                _ => Err(LexicalError::NounRequired),
            },
            LexemeRef::Authored { id } => {
                if id.language_id() != &self.language_id {
                    return Err(LexicalError::ForeignReference);
                }
                self.entries
                    .get(id)
                    .map(|e| e.depth)
                    .ok_or_else(|| LexicalError::LexemeUnavailableAtHead(owner.clone()))
            }
        }
    }
    fn sense_depth(&self, sense: &SenseRef) -> Result<usize> {
        self.owner_depth(&self.sense_info(sense)?.0)
    }
    pub fn animate(&self, expression: &NominalExpr) -> Result<bool> {
        match expression {
            NominalExpr::Sense { sense } => Ok(self.sense_info(sense)?.1),
            NominalExpr::MadeOf { head, material } => {
                self.sense_info(material)?;
                Ok(self.sense_info(head)?.1)
            }
            NominalExpr::SubjectParticipantOf { predicate } => {
                self.resolve_predicate(predicate)?;
                Ok(true)
            }
        }
    }
    /// Immutable local mutation. Project-global reservations, source-head
    /// reachability and CAS belong to the later finite aggregate, not this value.
    pub fn coin_noun(&self, at: FormationPoint, request: CoinNoun) -> Result<Self> {
        if request.lexeme_id.language_id() != &self.language_id
            || request.sense_id.language_id() != &self.language_id
        {
            return Err(LexicalError::ForeignReference);
        }
        validate_text(&request.label, &request.definition)?;
        if self.entries.contains_key(&request.lexeme_id)
            || self.senses.contains_key(&request.sense_id)
        {
            return Err(LexicalError::IdAlreadyUsed);
        }
        if self.entries.len() >= MAX_LEXEMES || self.senses.len() >= MAX_SENSES {
            return Err(LexicalError::Capacity);
        }
        let owner = LexemeRef::Authored {
            id: request.lexeme_id.clone(),
        };
        let (parts, canonical, animate, depth, meaning) = match &request.formation {
            Formation::Root { phones, animate } => {
                if phones.is_empty() || phones.len() > 32 {
                    return Err(LexicalError::FormTooLong);
                }
                if !phones.iter().any(|p| p.is_vowel()) {
                    return Err(LexicalError::InvalidCompleteWord);
                }
                (
                    vec![LexicalPart {
                        contribution: Contribution::Root {
                            owner: owner.clone(),
                        },
                        phones: phones.clone(),
                    }],
                    spell(phones),
                    *animate,
                    1,
                    SenseMeaning::Atomic {},
                )
            }
            Formation::MadeOf { head, material } => {
                let expression = NominalExpr::MadeOf {
                    head: head.clone(),
                    material: material.clone(),
                };
                let (parts, canonical) = self.productive_parts(&expression)?;
                (
                    parts,
                    canonical,
                    self.animate(&expression)?,
                    1 + self.sense_depth(head)?.max(self.sense_depth(material)?),
                    SenseMeaning::MadeOf {
                        head: head.clone(),
                        material: material.clone(),
                    },
                )
            }
            Formation::SubjectParticipantOf { predicate } => {
                let expression = NominalExpr::SubjectParticipantOf {
                    predicate: predicate.clone(),
                };
                let (parts, canonical) = self.productive_parts(&expression)?;
                (
                    parts,
                    canonical,
                    true,
                    1,
                    SenseMeaning::SubjectParticipantOf {
                        predicate: predicate.clone(),
                    },
                )
            }
        };
        if depth > MAX_DEPTH {
            return Err(LexicalError::FormationDepth);
        }
        if parts.iter().map(|p| p.phones.len()).sum::<usize>() > 128 {
            return Err(LexicalError::FormTooLong);
        }
        let forms = self.compile_forms(parts, canonical);
        let birth = BirthContext {
            at: at.clone(),
            rule_prefix: self.base.rules().to_vec(),
        };
        let entry = Entry {
            id: request.lexeme_id.clone(),
            birth,
            formation: request.formation,
            depth,
            forms,
        };
        self.project_entry(&entry, Number::Singular)?;
        self.project_entry(&entry, Number::Plural)?;
        let sense = SenseRecord {
            id: request.sense_id.clone(),
            owner,
            meaning,
            label: request.label,
            definition: request.definition,
            animate,
            at,
        };
        let mut candidate = self.clone();
        candidate.entries.insert(request.lexeme_id, entry);
        candidate.senses.insert(request.sense_id, sense);
        candidate.refresh_fingerprint();
        Ok(candidate)
    }
    pub fn add_noun_sense(&self, at: FormationPoint, request: AddNounSense) -> Result<Self> {
        if request.id.language_id() != &self.language_id {
            return Err(LexicalError::ForeignReference);
        }
        self.owner_depth(&request.owner)?;
        validate_text(&request.label, &request.definition)?;
        if self.senses.contains_key(&request.id) {
            return Err(LexicalError::IdAlreadyUsed);
        }
        if self.senses.len() >= MAX_SENSES {
            return Err(LexicalError::Capacity);
        }
        let mut candidate = self.clone();
        candidate.senses.insert(
            request.id.clone(),
            SenseRecord {
                id: request.id,
                owner: request.owner,
                meaning: SenseMeaning::Atomic {},
                label: request.label,
                definition: request.definition,
                animate: request.animate,
                at,
            },
        );
        candidate.refresh_fingerprint();
        Ok(candidate)
    }
    pub fn evolve(&self, changes: &[BuiltinChange], spelling: SpellingMode) -> Result<Self> {
        let rules: Vec<_> = changes.iter().copied().map(BuiltinChange::rule).collect();
        let mut candidate = self.clone();
        candidate.base = self
            .base
            .evolve(&rules, spelling)
            .map_err(|e| invalid(e.to_string()))?;
        for entry in candidate.entries.values() {
            candidate.project_entry(entry, Number::Singular)?;
            candidate.project_entry(entry, Number::Plural)?;
        }
        if candidate.base != self.base {
            candidate.bootstrap_proof = Arc::new(
                candidate
                    .base
                    .materialization_proof()
                    .map_err(|e| invalid(e.to_string()))?,
            );
        }
        candidate.refresh_fingerprint();
        Ok(candidate)
    }
    fn refresh_fingerprint(&mut self) {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Identity<'a> {
            kernel: &'static str,
            snapshot: &'static str,
            language_id: &'a LanguageId,
            bootstrap: String,
            activated: &'a FormationPoint,
            entries: Vec<&'a Entry>,
            senses: Vec<&'a SenseRecord>,
        }
        let identity = Identity {
            kernel: KERNEL,
            snapshot: SNAPSHOT,
            language_id: &self.language_id,
            bootstrap: self.base.fingerprint(),
            activated: &self.activated,
            entries: self.entries.values().collect(),
            senses: self.senses.values().collect(),
        };
        let bytes = serde_json::to_vec(&identity).expect("closed lexical identity");
        self.fingerprint = format!("{:x}", Sha256::digest(bytes));
    }
    fn current_plural(&self) -> Vec<Segment> {
        grammar::noun_phrase_words(
            &self.base,
            NounPhrase {
                noun: Noun::Person,
                number: Number::Plural,
            },
        )
        .iter()
        .flat_map(|w| w.morphs())
        .find(|m| m.kind() == MorphKind::Plural)
        .expect("selected grammar PL contribution")
        .segments()
        .to_vec()
    }
    fn canonical_plural(&self) -> String {
        spell(
            &MorphKind::Plural
                .grammatical_exponent(self.profile())
                .expect("PL exponent"),
        )
    }
    fn compile_forms(&self, parts: Vec<LexicalPart>, canonical: String) -> Forms {
        let mut singular = parts.clone();
        singular.push(LexicalPart {
            contribution: Contribution::Number {
                number: Number::Singular,
            },
            phones: vec![],
        });
        let singular = vec![BirthWord {
            parts: singular,
            canonical_spelling: canonical.clone(),
        }];
        let plural = LexicalPart {
            contribution: Contribution::Number {
                number: Number::Plural,
            },
            phones: self.current_plural(),
        };
        let plural = if self.profile() == ProfileId::AgglutinativeV1 {
            let mut parts = parts;
            parts.push(plural);
            vec![BirthWord {
                parts,
                canonical_spelling: format!("{canonical}{}", self.canonical_plural()),
            }]
        } else {
            vec![
                BirthWord {
                    parts,
                    canonical_spelling: canonical,
                },
                BirthWord {
                    parts: vec![plural],
                    canonical_spelling: self.canonical_plural(),
                },
            ]
        };
        Forms { singular, plural }
    }
    fn project_entry(&self, entry: &Entry, number: Number) -> Result<Vec<LexicalWord>> {
        if !self.base.rules().starts_with(&entry.birth.rule_prefix) {
            return Err(LexicalError::PrefixMismatch);
        }
        self.project_forms(
            &entry.forms,
            number,
            &self.base.rules()[entry.birth.rule_prefix.len()..],
            entry.birth.rule_prefix.len(),
            WordOrigin::Dictionary {
                owner: entry.id.clone(),
                birth: entry.birth.clone(),
                number,
            },
        )
    }
    fn project_forms(
        &self,
        forms: &Forms,
        number: Number,
        rules: &[SoundRule],
        offset: usize,
        origin: WordOrigin,
    ) -> Result<Vec<LexicalWord>> {
        let words = if number == Number::Singular {
            &forms.singular
        } else {
            &forms.plural
        };
        words
            .iter()
            .map(|word| {
                let input: Vec<_> = word.parts.iter().map(|p| p.phones.clone()).collect();
                let (output, traces) =
                    transform(&input, rules).map_err(|e| invalid(e.to_string()))?;
                let phones: Vec<_> = output.iter().flatten().copied().collect();
                if phones.len() > 258 {
                    return Err(LexicalError::FormTooLong);
                }
                if !phones.iter().any(|p| p.is_vowel()) {
                    return Err(LexicalError::InvalidCompleteWord);
                }
                let spelling = if self.base.spelling_mode() == SpellingMode::Conservative {
                    word.canonical_spelling.clone()
                } else {
                    spell(&phones)
                };
                Ok(LexicalWord {
                    parts: word
                        .parts
                        .iter()
                        .zip(output)
                        .map(|(part, phones)| LexicalPart {
                            contribution: part.contribution.clone(),
                            phones,
                        })
                        .collect(),
                    canonical_spelling: word.canonical_spelling.clone(),
                    spelling,
                    traces: traces
                        .into_iter()
                        .enumerate()
                        .map(|(i, trace)| AbsoluteTrace {
                            step: offset + i,
                            trace,
                        })
                        .collect(),
                    origin: origin.clone(),
                })
            })
            .collect()
    }
    fn convert_legacy(&self, current: &WordAnalysis, canonical: &WordAnalysis) -> LexicalWord {
        LexicalWord {
            parts: current
                .morphs()
                .iter()
                .map(|m| LexicalPart {
                    contribution: Contribution::Legacy {
                        contribution: m.kind(),
                    },
                    phones: m.segments().to_vec(),
                })
                .collect(),
            canonical_spelling: canonical.surface(),
            spelling: current.surface(),
            traces: current
                .traces()
                .iter()
                .cloned()
                .enumerate()
                .map(|(step, trace)| AbsoluteTrace { step, trace })
                .collect(),
            origin: WordOrigin::Builtin {},
        }
    }
    fn legacy_word(&self, kinds: &[MorphKind]) -> LexicalWord {
        self.convert_legacy(
            &WordAnalysis::new(&self.base, kinds),
            &WordAnalysis::new(&self.base.ancestor(), kinds),
        )
    }
    fn owner_forms(&self, owner: &LexemeRef, number: Number) -> Result<Vec<LexicalWord>> {
        match owner {
            LexemeRef::Builtin { id } => {
                let noun = match self.validate_builtin(id)? {
                    Lexeme::Noun(n) => n,
                    _ => return Err(LexicalError::NounRequired),
                };
                let phrase = NounPhrase { noun, number };
                let current = grammar::noun_phrase_words(&self.base, phrase);
                let canonical = grammar::noun_phrase_words(&self.base.ancestor(), phrase);
                Ok(current
                    .iter()
                    .zip(&canonical)
                    .map(|(a, b)| self.convert_legacy(a, b))
                    .collect())
            }
            LexemeRef::Authored { id } => {
                if id.language_id() != &self.language_id {
                    return Err(LexicalError::ForeignReference);
                }
                let entry = self
                    .entries
                    .get(id)
                    .ok_or_else(|| LexicalError::LexemeUnavailableAtHead(owner.clone()))?;
                self.project_entry(entry, number)
            }
        }
    }
    fn productive_parts(&self, expr: &NominalExpr) -> Result<(Vec<LexicalPart>, String)> {
        match expr {
            NominalExpr::Sense { .. } => Err(invalid(
                "a Sense uses its stored paradigm, not a new formation",
            )),
            NominalExpr::MadeOf { head, material } => {
                let material_words = self.nominal(&LexicalNounPhrase {
                    nominal: NominalExpr::Sense {
                        sense: material.clone(),
                    },
                    number: Number::Singular,
                })?;
                let head_words = self.nominal(&LexicalNounPhrase {
                    nominal: NominalExpr::Sense {
                        sense: head.clone(),
                    },
                    number: Number::Singular,
                })?;
                Ok((
                    vec![
                        LexicalPart {
                            contribution: Contribution::Source {
                                sense: Some(material.clone()),
                                predicate: None,
                                role: SourceRole::Material,
                            },
                            phones: material_words[0].phones(),
                        },
                        LexicalPart {
                            contribution: Contribution::Source {
                                sense: Some(head.clone()),
                                predicate: None,
                                role: SourceRole::Head,
                            },
                            phones: head_words[0].phones(),
                        },
                    ],
                    format!(
                        "{}{}",
                        material_words[0].canonical_spelling, head_words[0].canonical_spelling
                    ),
                ))
            }
            NominalExpr::SubjectParticipantOf { predicate } => {
                let actual = self.resolve_predicate(predicate)?;
                let word = self.legacy_word(&[
                    MorphKind::Root(Lexeme::Predicate(actual)),
                    MorphKind::Present,
                ]);
                let namespace = EntityId::parse(self.language_id.as_str()).expect("typed language");
                let raw = vec![Segment::N, Segment::A];
                let (current, _) = transform(&[raw.clone()], self.base.rules())
                    .map_err(|e| invalid(e.to_string()))?;
                Ok((
                    vec![
                        LexicalPart {
                            contribution: Contribution::Source {
                                sense: None,
                                predicate: Some(predicate.clone()),
                                role: SourceRole::Predicate,
                            },
                            phones: word.phones(),
                        },
                        LexicalPart {
                            contribution: Contribution::Nominalizer {
                                morpheme: EntityId::derive(
                                    EntityKind::Morpheme,
                                    &namespace,
                                    "subject-participant-na-v1",
                                ),
                                construction: EntityId::derive(
                                    EntityKind::Construction,
                                    &namespace,
                                    "subject-participant-v1",
                                ),
                            },
                            phones: current[0].clone(),
                        },
                    ],
                    format!("{}{}", word.canonical_spelling, spell(&raw)),
                ))
            }
        }
    }
    pub fn nominal(&self, phrase: &LexicalNounPhrase) -> Result<Vec<LexicalWord>> {
        match &phrase.nominal {
            NominalExpr::Sense { sense } => {
                self.owner_forms(&self.sense_info(sense)?.0, phrase.number)
            }
            expression => {
                self.animate(expression)?;
                let (parts, canonical) = self.productive_parts(expression)?;
                if parts.iter().map(|p| p.phones.len()).sum::<usize>() > 256 {
                    return Err(LexicalError::FormTooLong);
                }
                let forms = self.compile_forms(parts, canonical);
                self.project_forms(
                    &forms,
                    phrase.number,
                    &[],
                    self.base.rules().len(),
                    WordOrigin::Productive {
                        expression: expression.clone(),
                        snapshot: self.fingerprint.clone(),
                        number: phrase.number,
                    },
                )
            }
        }
    }
}

fn validate_text(label: &str, definition: &str) -> Result<()> {
    if label.trim().is_empty()
        || label.len() > 256
        || definition.trim().is_empty()
        || definition.len() > 2048
    {
        return Err(invalid("label/definition empty or too long"));
    }
    Ok(())
}
fn validate_history(rules: &[SoundRule]) -> Result<()> {
    let supported = [
        BuiltinChange::IntervocalicVoicing.rule(),
        BuiltinChange::FinalFrontVowelLoss.rule(),
        BuiltinChange::SibilantStopMerger.rule(),
    ];
    if rules.iter().any(|r| !supported.contains(r)) {
        return Err(LexicalError::UnsupportedHistory);
    }
    Ok(())
}
