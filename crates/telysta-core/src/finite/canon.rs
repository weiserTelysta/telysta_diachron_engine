//! Source-bound author intent under ADR-015 §12. Only the finite transaction
//! attaches this append-only journal to an accepted project. Intent never grants
//! a surface reading, changes lexical identity or supplies unknown pronunciation.
use super::{model::*, samples::*, transaction::FiniteProject, BranchId};
use crate::{
    execution_identity::{OperationId, RunId},
    preview::Meaning,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct CanonId(String);
impl CanonId {
    pub fn parse(value: impl Into<String>) -> Result<Self, FiniteError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 128
            || !value
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        {
            return Err(invalid(
                "canon id must be 1..128 ASCII letters, digits, - or _",
            ));
        }
        Ok(Self(value))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl<'de> Deserialize<'de> for CanonId {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::parse(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum CanonBinding {
    UndecidedSpelling {},
    Lexeme {
        id: FiniteLexemeId,
    },
    Meaning {
        meaning: Meaning,
    },
    Sense {
        id: crate::preview::lexical::SenseRef,
    },
    LexicalMeaning {
        meaning: Box<crate::preview::lexical::LexicalMeaning>,
    },
    NamedReferent {
        name: crate::preview::lexical::LexemeId,
        referent: crate::preview::lexical::reference::ReferentId,
        context: crate::preview::lexical::reference::ContextInput,
    },
    ReferenceMeaning {
        meaning: Box<crate::preview::lexical::reference::ReferenceMeaning>,
        context: crate::preview::lexical::reference::ContextInput,
    },
}
impl CanonBinding {
    pub(super) fn normalized(&self) -> Result<Self, FiniteError> {
        let mut value = self.clone();
        if let Self::NamedReferent { context, .. } | Self::ReferenceMeaning { context, .. } =
            &mut value
        {
            super::reference::normalize_context(context)?;
        }
        Ok(value)
    }
    fn context_snapshot(
        &self,
        project: &FiniteProject,
    ) -> Result<Option<super::reference_workspace::ContextSnapshot>, FiniteError> {
        match self {
            Self::NamedReferent { context, .. } | Self::ReferenceMeaning { context, .. } => {
                Ok(Some(project.snapshot_context(context.clone())?))
            }
            _ => Ok(None),
        }
    }
    fn validate(&self, sample: &SampleRecord, project: &FiniteProject) -> Result<(), FiniteError> {
        match (self, &sample.input) {
            (Self::NamedReferent { name, referent, .. }, input) if input.is_surface() => {
                let snapshot = self
                    .context_snapshot(project)?
                    .expect("explicit intent Context");
                let context = snapshot.context(project.project_id())?;
                let language = project.reference_language().ok_or_else(|| {
                    invalid("NamedReferent intent requires active Reference layer")
                })?;
                language.validate_source_context(&context)?;
                language.resolve_mention(
                    &crate::preview::lexical::reference::Mention::Named {
                        name: name.clone(),
                        referent: referent.clone(),
                    },
                    &context,
                )?;
                Ok(())
            }
            (Self::ReferenceMeaning { meaning, .. }, input) => {
                if !input.is_surface()
                    && !matches!(input, SampleInput::ReferenceMeaningRequest { .. })
                {
                    return Err(invalid(
                        "legacy typed sources cannot acquire Reference canon",
                    ));
                }
                let snapshot = self
                    .context_snapshot(project)?
                    .expect("explicit intent Context");
                if let SampleInput::ReferenceMeaningRequest {
                    meaning: original,
                    context,
                } = input
                {
                    let mut original_context = context.clone();
                    super::reference::normalize_context(&mut original_context)?;
                    if meaning != original || snapshot.input != original_context {
                        return Err(invalid(
                            "canon cannot change typed Reference meaning or Context",
                        ));
                    }
                }
                let context = snapshot.context(project.project_id())?;
                let language = project
                    .reference_language()
                    .ok_or_else(|| invalid("Reference intent requires active layer"))?;
                // A typed source reuses its already-validated original naming
                // associations. Unused names may be absent at this target head;
                // realization still requires every actually used name/role.
                if !matches!(input, SampleInput::ReferenceMeaningRequest { .. }) {
                    language.validate_source_context(&context)?;
                }
                language.realize(meaning, &context)?;
                Ok(())
            }
            (Self::Sense { id }, input) if input.is_surface() => {
                let language = project
                    .lexical_component()
                    .ok_or(crate::preview::lexical::LexicalError::LexicalLayerNotEnabled)?;
                language
                    .animate(&crate::preview::lexical::NominalExpr::Sense { sense: id.clone() })?;
                Ok(())
            }
            (Self::LexicalMeaning { meaning }, input) => {
                let language = project
                    .lexical_component()
                    .ok_or(crate::preview::lexical::LexicalError::LexicalLayerNotEnabled)?;
                let expected = match input {
                    SampleInput::LexicalMeaningRequest { meaning } => {
                        Some(meaning.as_ref().clone())
                    }
                    SampleInput::MeaningRequest { meaning } => {
                        Some(language.adapt_meaning(meaning))
                    }
                    SampleInput::SurfaceText { .. } => None,
                    SampleInput::ReferenceSurfaceText { .. } => None,
                    SampleInput::ReferenceMeaningRequest { .. } => {
                        return Err(invalid("Reference source requires Reference canon binding"))
                    }
                };
                if expected.is_some_and(|source| &source != meaning.as_ref()) {
                    return Err(invalid("canon cannot reinterpret a typed meaning request"));
                }
                language.realize(meaning)?;
                Ok(())
            }
            (Self::UndecidedSpelling {}, input) if input.is_surface() => Ok(()),
            (Self::Lexeme { id }, input) if input.is_surface() => {
                let actual = project.lexeme_id(id.lexeme());
                if &actual != id {
                    return Err(invalid(
                        "canon lexeme does not belong to this language/profile",
                    ));
                }
                Ok(())
            }
            (Self::Meaning { meaning }, input) => {
                if matches!(
                    input,
                    SampleInput::LexicalMeaningRequest { .. }
                        | SampleInput::ReferenceMeaningRequest { .. }
                ) {
                    return Err(invalid("lexical meaning requires lexical canon binding"));
                }
                if let SampleInput::MeaningRequest { meaning: source } = input {
                    if source != meaning {
                        return Err(invalid("canon cannot reinterpret a typed MeaningRequest"));
                    }
                }
                if let Some(language) = project.lexical_component() {
                    language.realize(&language.adapt_meaning(meaning))?;
                } else {
                    project
                        .bootstrap_language()
                        .realize(meaning)
                        .map_err(|gap| invalid(gap.to_string()))?;
                }
                Ok(())
            }
            _ => Err(invalid(
                "canon binding is not applicable to this sample kind",
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(super) enum CanonAction {
    Confirm {
        id: CanonId,
        sample_id: String,
        expected_source_hash: ObjectHash,
        binding: Box<CanonBinding>,
    },
    Revoke {
        id: CanonId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DecisionContext {
    pub head: HistoryHead,
    pub branch: BranchId,
    pub operation_id: OperationId,
    pub run_id: RunId,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Confirmation {
    pub id: CanonId,
    pub source_hash: ObjectHash,
    pub source: SampleRecord,
    pub binding: CanonBinding,
    pub at: DecisionContext,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub intent_context_snapshot: Option<super::reference_workspace::ContextSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum CanonDecision {
    Confirm { confirmation: Box<Confirmation> },
    Revoke { id: CanonId, at: DecisionContext },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CanonJournal {
    pub(super) decisions: Vec<CanonDecision>,
}
pub fn source_hash(source: &SampleRecord) -> ObjectHash {
    ObjectHash::parse(domain("telysta-finite-canon-source.v1", source)).expect("SHA256")
}
impl CanonJournal {
    pub fn decisions(&self) -> &[CanonDecision] {
        &self.decisions
    }
    pub fn active(&self) -> Vec<&Confirmation> {
        self.decisions.iter().filter_map(|decision| match decision {
            CanonDecision::Confirm { confirmation } if !self.decisions.iter().any(|entry|
                matches!(entry, CanonDecision::Revoke { id, .. } if id == &confirmation.id)) => Some(confirmation.as_ref()),
            _ => None,
        }).collect()
    }
    pub(super) fn check_remove(&self, sample_id: &str) -> Result<(), FiniteError> {
        if self
            .active()
            .iter()
            .any(|record| record.source.id == sample_id)
        {
            return Err(invalid(
                "revoke the active canon confirmation before removing its source",
            ));
        }
        Ok(())
    }
    pub(super) fn apply(
        &self,
        project: &FiniteProject,
        action: CanonAction,
        operation_id: OperationId,
        run_id: RunId,
        reason: String,
    ) -> Result<Self, FiniteError> {
        text(&reason, "canon author reason", 2048)?;
        let at = DecisionContext {
            head: project.head().clone(),
            branch: project.active_branch(),
            operation_id,
            run_id,
            reason,
        };
        let decision = match action {
            CanonAction::Confirm {
                id,
                sample_id,
                expected_source_hash,
                binding,
            } => {
                if self.decisions.iter().any(|entry|
                    matches!(entry, CanonDecision::Confirm { confirmation } if confirmation.id == id)) {
                    return Err(invalid("canon identity cannot be reused"));
                }
                if self
                    .active()
                    .iter()
                    .any(|record| record.source.id == sample_id)
                {
                    return Err(invalid("sample already has an active canon confirmation"));
                }
                let source = project
                    .resolve_source_record(&sample_id)?
                    .ok_or_else(|| invalid("confirm requires an existing saved sample"))?;
                if source_hash(source) != expected_source_hash {
                    return Err(invalid("canon source hash mismatch"));
                }
                binding.validate(source, project)?;
                let intent_context_snapshot = binding.context_snapshot(project)?;
                CanonDecision::Confirm {
                    confirmation: Box::new(Confirmation {
                        id,
                        source_hash: expected_source_hash,
                        source: source.clone(),
                        binding: *binding,
                        at,
                        intent_context_snapshot,
                    }),
                }
            }
            CanonAction::Revoke { id } => {
                if !self.active().iter().any(|record| record.id == id) {
                    return Err(invalid("revoke requires an active canon confirmation"));
                }
                CanonDecision::Revoke { id, at }
            }
        };
        let mut after = self.clone();
        after.decisions.push(decision);
        Ok(after)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        execution_identity::ProjectId,
        finite::{FiniteCommand, FiniteRequest, FiniteTransaction},
        preview::{
            history::{BuiltinChange, SpellingMode},
            Lexeme, Noun, NounPhrase, Number, Polarity, Predicate, ProfileId, SpeechAct, Tense,
        },
    };
    fn meaning() -> Meaning {
        Meaning {
            subject: NounPhrase {
                noun: Noun::Hunter,
                number: Number::Singular,
            },
            predicate: Predicate::Sleep,
            object: None,
            polarity: Polarity::Positive,
            tense: Tense::Present,
            speech_act: SpeechAct::Statement,
        }
    }
    fn target(language_id: LanguageId, profile: &str, lexeme: Lexeme) -> FiniteLexemeId {
        serde_json::from_value(serde_json::json!({
            "languageId": language_id, "profile": profile, "lexeme": lexeme,
        }))
        .unwrap()
    }
    fn project(profile: ProfileId) -> FiniteProject {
        let samples = ["telysta", "weiser"]
            .into_iter()
            .map(|name| SampleChange::Add {
                id: name.into(),
                input: SampleInput::SurfaceText { text: name.into() },
                annotation: "原拼写保留；含义/读音未定".into(),
                source: SourceBinding::BindToResult,
            })
            .chain(std::iter::once(SampleChange::Add {
                id: "meaning".into(),
                input: SampleInput::MeaningRequest { meaning: meaning() },
                annotation: String::new(),
                source: SourceBinding::BindToResult,
            }))
            .collect();
        let request = FiniteRequest::new(
            ProjectId::new("canon-draft").unwrap(),
            LanguageId::new("canon-draft").unwrap(),
            "root",
            OperationId::new("root").unwrap(),
            RunId::new("root").unwrap(),
            None,
            None,
            "作者创建祖语",
            FiniteCommand::Language {
                action: LanguageAction::CreateRoot {
                    spec: RootSpec::for_profile(profile, 42, "draft test", SpellingMode::Phonemic)
                        .unwrap(),
                },
                sample_changes: samples,
            },
        )
        .unwrap();
        FiniteTransaction::create(request).unwrap().into_project()
    }
    fn confirm(
        project: &FiniteProject,
        id: &str,
        sample_id: &str,
        binding: CanonBinding,
    ) -> CanonAction {
        CanonAction::Confirm {
            id: CanonId::parse(id).unwrap(),
            sample_id: sample_id.into(),
            expected_source_hash: source_hash(
                project
                    .samples()
                    .iter()
                    .find(|s| s.id == sample_id)
                    .unwrap(),
            ),
            binding: Box::new(binding),
        }
    }
    fn apply(
        journal: &CanonJournal,
        project: &FiniteProject,
        key: &str,
        action: CanonAction,
    ) -> Result<CanonJournal, FiniteError> {
        journal.apply(
            project,
            action,
            OperationId::new(key).unwrap(),
            RunId::new(key).unwrap(),
            "作者明确决定".into(),
        )
    }

    #[test]
    fn preserves_unresolved_names_and_revoke_keeps_every_old_decision() {
        for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
            let project = project(profile);
            let before = project.objects();
            let empty = CanonJournal::default();
            let first = apply(
                &empty,
                &project,
                "confirm",
                confirm(
                    &project,
                    "first",
                    "telysta",
                    CanonBinding::UndecidedSpelling {},
                ),
            )
            .unwrap();
            let both = apply(
                &first,
                &project,
                "second",
                confirm(
                    &project,
                    "second",
                    "weiser",
                    CanonBinding::UndecidedSpelling {},
                ),
            )
            .unwrap();
            assert!(empty.decisions.is_empty());
            assert_eq!(both.active().len(), 2);
            for record in both.active() {
                assert!(matches!(
                    record.source.original_evaluation,
                    SampleEvaluation::Gap { .. }
                ));
                assert_eq!(record.source_hash, source_hash(&record.source));
                assert_eq!(record.at.head, *project.head());
                assert!(both.check_remove(&record.source.id).is_err());
            }
            let revoked = apply(
                &both,
                &project,
                "revoke",
                CanonAction::Revoke {
                    id: CanonId::parse("first").unwrap(),
                },
            )
            .unwrap();
            assert!(revoked.decisions.starts_with(&both.decisions));
            assert_eq!(revoked.active().len(), 1);
            assert!(revoked.check_remove("telysta").is_ok());
            assert!(revoked.check_remove("weiser").is_err());
            assert_eq!(project.objects(), before);
            let encoded = serde_json::to_string(&revoked).unwrap();
            assert_eq!(
                serde_json::from_str::<CanonJournal>(&encoded).unwrap(),
                revoked
            );
        }
    }

    #[test]
    fn confirmation_branch_is_distinct_from_immutable_sample_source() {
        let project = project(ProfileId::AgglutinativeV1);
        let source = project.samples()[0].clone();
        let authority = FiniteAuthorityHash::parse("a".repeat(64)).unwrap();
        let fork = FiniteRequest::branch_request(
            &project,
            authority.clone(),
            "fork",
            OperationId::new("fork").unwrap(),
            RunId::new("fork").unwrap(),
            "独立分支",
            FiniteCommand::ForkBranch {
                branch_id: BranchId::parse("north").unwrap(),
                label: "北方".into(),
                source_branch: BranchId::main(),
                source_head: project.head().clone(),
            },
        )
        .unwrap();
        let forked = FiniteTransaction::apply(&project, fork)
            .unwrap()
            .into_project();
        let change = FiniteRequest::branch_request(
            &forked,
            authority,
            "change",
            OperationId::new("change").unwrap(),
            RunId::new("change").unwrap(),
            "北方浊化",
            FiniteCommand::Language {
                action: LanguageAction::AppendSoundChanges {
                    changes: vec![BuiltinChange::IntervocalicVoicing],
                },
                sample_changes: vec![],
            },
        )
        .unwrap();
        let evolved = FiniteTransaction::apply(&forked, change)
            .unwrap()
            .into_project();
        let journal = apply(
            &CanonJournal::default(),
            &evolved,
            "confirm",
            confirm(
                &evolved,
                "name",
                "telysta",
                CanonBinding::UndecidedSpelling {},
            ),
        )
        .unwrap();
        let record = journal.active()[0];
        assert_eq!(record.source, source);
        assert_ne!(record.source.source_head, record.at.head);
        assert_eq!(record.at.head, *evolved.head());
        assert_eq!(record.at.branch.as_str(), "north");
    }

    #[test]
    fn rejects_reused_ids_active_duplicates_stale_sources_and_invalid_intent() {
        let project = project(ProfileId::AgglutinativeV1);
        let empty = CanonJournal::default();
        let valid = confirm(
            &project,
            "first",
            "telysta",
            CanonBinding::UndecidedSpelling {},
        );
        let confirmed = apply(&empty, &project, "first", valid.clone()).unwrap();
        assert!(apply(&confirmed, &project, "duplicate", valid.clone()).is_err());
        assert!(apply(
            &confirmed,
            &project,
            "duplicate-source",
            confirm(
                &project,
                "other",
                "telysta",
                CanonBinding::Meaning { meaning: meaning() }
            )
        )
        .is_err());
        let revoked = apply(
            &confirmed,
            &project,
            "revoke",
            CanonAction::Revoke {
                id: CanonId::parse("first").unwrap(),
            },
        )
        .unwrap();
        assert!(apply(&revoked, &project, "reuse", valid.clone()).is_err());
        assert!(apply(
            &revoked,
            &project,
            "twice",
            CanonAction::Revoke {
                id: CanonId::parse("first").unwrap()
            }
        )
        .is_err());
        assert!(apply(
            &revoked,
            &project,
            "new-id",
            confirm(
                &project,
                "new",
                "telysta",
                CanonBinding::UndecidedSpelling {}
            )
        )
        .is_ok());
        for index in 0..5 {
            let mut action = valid.clone();
            if let CanonAction::Confirm {
                sample_id,
                expected_source_hash,
                binding,
                ..
            } = &mut action
            {
                match index {
                    0 => *sample_id = "missing".into(),
                    1 => *expected_source_hash = source_hash(&project.samples()[1]),
                    2 => {
                        **binding = CanonBinding::Lexeme {
                            id: target(
                                LanguageId::new("foreign").unwrap(),
                                project.root_spec().profile(),
                                Lexeme::Noun(Noun::Hunter),
                            ),
                        }
                    }
                    3 => {
                        **binding = CanonBinding::Lexeme {
                            id: target(
                                project.language_id().clone(),
                                "unknown.v1",
                                Lexeme::Noun(Noun::Hunter),
                            ),
                        }
                    }
                    _ => {
                        let mut question = meaning();
                        question.speech_act = SpeechAct::Question;
                        **binding = CanonBinding::Meaning { meaning: question };
                    }
                }
            }
            assert!(apply(&empty, &project, "invalid", action).is_err());
            assert!(empty.decisions.is_empty());
        }
        let mut other = meaning();
        other.tense = Tense::Past;
        assert!(apply(
            &empty,
            &project,
            "mismatch",
            confirm(
                &project,
                "typed",
                "meaning",
                CanonBinding::Meaning { meaning: other }
            )
        )
        .is_err());
        assert!(apply(
            &empty,
            &project,
            "wrong-kind",
            confirm(
                &project,
                "typed",
                "meaning",
                CanonBinding::UndecidedSpelling {}
            )
        )
        .is_err());
    }

    #[test]
    fn declared_intent_never_supplies_a_successful_surface_analysis() {
        let project = project(ProfileId::AgglutinativeV1);
        let root = project.lexeme_id(Lexeme::Noun(Noun::Hunter));
        let binding = CanonBinding::Lexeme { id: root };
        let journal = apply(
            &CanonJournal::default(),
            &project,
            "lexeme",
            confirm(&project, "lexeme", "telysta", binding),
        )
        .unwrap();
        let journal = apply(
            &journal,
            &project,
            "meaning",
            confirm(
                &project,
                "meaning",
                "weiser",
                CanonBinding::Meaning { meaning: meaning() },
            ),
        )
        .unwrap();
        assert_eq!(journal.active().len(), 2);
        assert!(project.bootstrap_language().analyze("telysta").is_err());
        assert!(project.bootstrap_language().analyze("weiser").is_err());
        assert!(project
            .current_samples()
            .unwrap()
            .iter()
            .take(2)
            .all(|s| matches!(s.evaluation, SampleEvaluation::Gap { .. })));
    }

    #[test]
    fn draft_wire_is_closed_and_source_hash_covers_annotation_and_exact_spelling() {
        for raw in [
            r#"{"kind":"undecidedSpelling","meaning":"invented"}"#,
            r#"{"kind":"undecidedSpelling","kind":"undecidedSpelling"}"#,
        ] {
            assert!(serde_json::from_str::<CanonBinding>(raw).is_err());
        }
        for raw in ["", "a b", "北方", "a/b"] {
            assert!(CanonId::parse(raw).is_err());
        }
        assert!(CanonId::parse("x".repeat(129)).is_err());
        let project = project(ProfileId::AgglutinativeV1);
        let original = &project.samples()[0];
        let mut changed = original.clone();
        changed.annotation.push('!');
        assert_ne!(source_hash(original), source_hash(&changed));
        changed = original.clone();
        changed.input = SampleInput::SurfaceText {
            text: "Telysta".into(),
        };
        assert_ne!(source_hash(original), source_hash(&changed));
    }
}
