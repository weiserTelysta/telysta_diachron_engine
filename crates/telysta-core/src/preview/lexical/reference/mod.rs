//! ADR-018 pure reference relation. No Deserialize/import path, project writer,
//! registry, Scene history or DAG authority is provided by this value. Formation
//! points and known referents remain checked caller declarations until the
//! finite transaction supplies actual saved prefixes and global reservations.
mod model;
mod query;
mod report;
#[cfg(test)]
mod tests;
use super::{
    AbsoluteTrace, AddNounSense, BirthContext, CoinNoun, FormationPoint, LexemeId, LexicalError,
    LexicalLanguage, LexicalMeaning, LexicalNounPhrase, LexicalWord, NominalExpr, PredicateRef,
};
use crate::{
    execution_identity::ProjectId,
    preview::{
        history::{transform, BuiltinChange, SpellingMode},
        phonology::{spell, Segment},
        Meaning, MorphKind, Noun, NounPhrase, Number, Polarity, Predicate, SpeechAct, Tense,
    },
};
pub use model::*;
use model::{invalid, BirthForm, R};
pub use report::{ReferenceReading, ReferenceReport, SceneLineInput, REPORT_SCHEMA};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceLanguage {
    project_id: ProjectId,
    lexical: LexicalLanguage,
    activated: FormationPoint,
    names: BTreeMap<LexemeId, NameRecord>,
    // Retired words keep their local mint reservation and immutable birth plan.
    // Formal integration additionally reserves IDs in every sibling branch.
    pronouns: BTreeMap<LexemeId, BirthForm>,
    active_pronouns: Option<(LexemeId, LexemeId)>,
    fingerprint: String,
}
impl ReferenceLanguage {
    pub fn enable(
        project_id: ProjectId,
        lexical: LexicalLanguage,
        at: FormationPoint,
        pronouns: Option<DeicticWords>,
    ) -> R<Self> {
        let mut language = Self {
            project_id,
            lexical,
            activated: at.clone(),
            names: BTreeMap::new(),
            pronouns: BTreeMap::new(),
            active_pronouns: None,
            fingerprint: String::new(),
        };
        if let Some(pair) = pronouns {
            language = language.set_deictic_words(at, Some(pair))?;
        } else {
            language.refresh_fingerprint();
        }
        Ok(language)
    }
    pub fn language_id(&self) -> &crate::finite::LanguageId {
        self.lexical.language_id()
    }
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
    /// This component deliberately omits the active reference relation.
    pub fn lexical_component(&self) -> &LexicalLanguage {
        &self.lexical
    }
    pub fn names(&self) -> impl Iterator<Item = &NameRecord> {
        self.names.values()
    }
    pub fn adapt_meaning(&self, meaning: &LexicalMeaning) -> ReferenceMeaning {
        ReferenceMeaning {
            subject: Mention::Common {
                phrase: meaning.subject.clone(),
            },
            predicate: meaning.predicate.clone(),
            object: meaning.object.as_ref().map(|phrase| Mention::Common {
                phrase: phrase.clone(),
            }),
            tense: meaning.tense,
            polarity: meaning.polarity,
            speech_act: meaning.speech_act,
        }
    }
    fn unused_id(&self, id: &LexemeId) -> R<()> {
        if id.language_id() != self.lexical.language_id() {
            return Err(ReferenceError::ForeignReference);
        }
        if self.lexical.entries.contains_key(id)
            || self.names.contains_key(id)
            || self.pronouns.contains_key(id)
        {
            return Err(ReferenceError::IdAlreadyUsed);
        }
        Ok(())
    }
    fn root_form(&self, at: FormationPoint, input: &DeicticWordInput) -> R<BirthForm> {
        self.unused_id(&input.id)?;
        if input.phones.is_empty() || input.phones.len() > 32 {
            return Err(ReferenceError::FormTooLong);
        }
        let form = BirthForm {
            id: input.id.clone(),
            birth: BirthContext {
                at,
                rule_prefix: self.lexical.base.rules().to_vec(),
            },
            parts: vec![input.phones.clone()],
            canonical: spell(&input.phones),
            animate: input.animate,
        };
        self.project_form(&form)?;
        Ok(form)
    }
    pub fn set_deictic_words(&self, at: FormationPoint, pair: Option<DeicticWords>) -> R<Self> {
        let mut candidate = self.clone();
        candidate.active_pronouns = if let Some(pair) = pair {
            if pair.speaker.id == pair.addressee.id {
                return Err(ReferenceError::IdAlreadyUsed);
            }
            if self.pronouns.len() + 2 > MAX_PRONOUNS {
                return Err(ReferenceError::Capacity);
            }
            let speaker = self.root_form(at.clone(), &pair.speaker)?;
            let addressee = self.root_form(at, &pair.addressee)?;
            candidate.pronouns.insert(speaker.id.clone(), speaker);
            candidate.pronouns.insert(addressee.id.clone(), addressee);
            Some((pair.speaker.id, pair.addressee.id))
        } else {
            if self.active_pronouns.is_none() {
                return Err(ReferenceError::NoChange);
            }
            None
        };
        candidate.refresh_fingerprint();
        Ok(candidate)
    }
    pub fn coin_name(&self, at: FormationPoint, request: CoinName) -> R<Self> {
        self.unused_id(&request.id)?;
        super::validate_text(&request.label, &request.definition)?;
        if self.names.len() >= MAX_NAMES {
            return Err(ReferenceError::Capacity);
        }
        let form = match &request.formation {
            NameFormation::Root { phones } => self.root_form(
                at,
                &DeicticWordInput {
                    id: request.id.clone(),
                    phones: phones.clone(),
                    animate: request.animate,
                },
            )?,
            NameFormation::FromNominal { expression } => {
                let words = self.lexical.nominal(&LexicalNounPhrase {
                    nominal: expression.clone(),
                    number: Number::Singular,
                })?;
                if words.len() != 1 {
                    return Err(invalid(
                        "this name scheme requires one complete singular word",
                    ));
                }
                let word = &words[0];
                BirthForm {
                    id: request.id.clone(),
                    birth: BirthContext {
                        at,
                        rule_prefix: self.lexical.base.rules().to_vec(),
                    },
                    parts: word.parts.iter().map(|part| part.phones.clone()).collect(),
                    canonical: word.canonical_spelling.clone(),
                    animate: request.animate,
                }
            }
        };
        self.project_form(&form)?;
        let mut candidate = self.clone();
        candidate
            .names
            .insert(request.id.clone(), NameRecord { request, form });
        candidate.refresh_fingerprint();
        Ok(candidate)
    }
    pub fn coin_noun(&self, at: FormationPoint, request: CoinNoun) -> R<Self> {
        self.unused_id(&request.lexeme_id)?;
        let mut candidate = self.clone();
        candidate.lexical = self.lexical.coin_noun(at, request)?;
        candidate.refresh_fingerprint();
        Ok(candidate)
    }
    pub fn add_noun_sense(&self, at: FormationPoint, request: AddNounSense) -> R<Self> {
        let mut candidate = self.clone();
        candidate.lexical = self.lexical.add_noun_sense(at, request)?;
        candidate.refresh_fingerprint();
        Ok(candidate)
    }
    pub fn evolve(&self, changes: &[BuiltinChange], spelling: SpellingMode) -> R<Self> {
        let mut candidate = self.clone();
        candidate.lexical = self.lexical.evolve(changes, spelling)?;
        for name in candidate.names.values() {
            candidate.project_form(&name.form)?;
        }
        for role in [DeicticRole::Speaker, DeicticRole::Addressee] {
            if candidate.active_pronouns.is_some() {
                candidate.deictic_word(role)?;
            }
        }
        candidate.refresh_fingerprint();
        Ok(candidate)
    }
    fn project_form(&self, form: &BirthForm) -> R<ReferenceWord> {
        if !self
            .lexical
            .base
            .rules()
            .starts_with(&form.birth.rule_prefix)
        {
            return Err(ReferenceError::PrefixMismatch);
        }
        let offset = form.birth.rule_prefix.len();
        let (parts, traces) = transform(&form.parts, &self.lexical.base.rules()[offset..])
            .map_err(|e| invalid(e.to_string()))?;
        let phones: Vec<_> = parts.iter().flatten().copied().collect();
        if phones.len() > 258 {
            return Err(ReferenceError::FormTooLong);
        }
        if !phones.iter().any(|phone| phone.is_vowel()) {
            return Err(ReferenceError::InvalidCompleteWord);
        }
        Ok(ReferenceWord {
            owner: form.id.clone(),
            birth: form.birth.clone(),
            spelling: if self.lexical.base.spelling_mode() == SpellingMode::Conservative {
                form.canonical.clone()
            } else {
                spell(&phones)
            },
            canonical_spelling: form.canonical.clone(),
            parts,
            traces: traces
                .into_iter()
                .enumerate()
                .map(|(i, trace)| AbsoluteTrace {
                    step: offset + i,
                    trace,
                })
                .collect(),
        })
    }
    pub fn name_word(&self, id: &LexemeId) -> R<ReferenceWord> {
        if id.language_id() != self.language_id() {
            return Err(ReferenceError::ForeignReference);
        }
        let record = self
            .names
            .get(id)
            .ok_or_else(|| ReferenceError::NameUnavailable(id.clone()))?;
        self.project_form(&record.form)
    }
    fn pronoun_form(&self, role: DeicticRole) -> R<&BirthForm> {
        let (speaker, addressee) = self
            .active_pronouns
            .as_ref()
            .ok_or(ReferenceError::DeicticWordsDisabled)?;
        Ok(&self.pronouns[if role == DeicticRole::Speaker {
            speaker
        } else {
            addressee
        }])
    }
    pub fn deictic_word(&self, role: DeicticRole) -> R<ReferenceWord> {
        self.project_form(self.pronoun_form(role)?)
    }
    /// Use this stricter check when creating a new source. Re-evaluation uses
    /// the original context and permits unused names absent at the target head.
    pub fn validate_source_context(&self, context: &ReferenceContext) -> R<()> {
        context.check_scope(self)?;
        for pair in &context.input().names {
            self.name_word(&pair.name)?;
        }
        Ok(())
    }
    pub fn resolve_mention(
        &self,
        mention: &Mention,
        context: &ReferenceContext,
    ) -> R<Option<ReferentId>> {
        context.check_scope(self)?;
        match mention {
            Mention::Common { phrase } => {
                self.lexical.animate(&phrase.nominal)?;
                Ok(None)
            }
            Mention::Named { name, referent } => {
                self.name_word(name)?;
                if referent.project_id() != &self.project_id {
                    return Err(ReferenceError::ForeignReference);
                }
                if !context.input().names.contains(&NamingBinding {
                    name: name.clone(),
                    referent: referent.clone(),
                }) {
                    return Err(ReferenceError::MissingNamingBinding);
                }
                Ok(Some(referent.clone()))
            }
            Mention::Deictic { role } => {
                self.pronoun_form(*role)?;
                let referent = match role {
                    DeicticRole::Speaker => &context.input().speaker,
                    DeicticRole::Addressee => &context.input().addressee,
                };
                referent
                    .clone()
                    .map(Some)
                    .ok_or(ReferenceError::MissingRole(*role))
            }
        }
    }
    fn refresh_fingerprint(&mut self) {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Identity<'a> {
            kernel: &'static str,
            snapshot: &'static str,
            project_id: &'a ProjectId,
            lexical: &'a str,
            activated: &'a FormationPoint,
            names: Vec<&'a NameRecord>,
            pronouns: Vec<&'a BirthForm>,
            active_pronouns: &'a Option<(LexemeId, LexemeId)>,
        }
        let bytes = serde_json::to_vec(&Identity {
            kernel: KERNEL,
            snapshot: SNAPSHOT,
            project_id: &self.project_id,
            lexical: self.lexical.fingerprint(),
            activated: &self.activated,
            names: self.names.values().collect(),
            pronouns: self.pronouns.values().collect(),
            active_pronouns: &self.active_pronouns,
        })
        .expect("closed reference identity");
        self.fingerprint = format!("{:x}", Sha256::digest(bytes));
    }
}
