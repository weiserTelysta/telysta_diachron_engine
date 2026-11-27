//! The finite aggregate supplies real accepted parent/branch contexts; no
//! serialized birth cache or report is a construction capability.
use super::reference::ReferenceContract;
use super::{model::*, samples::*, FiniteProject};
use crate::preview::lexical::reference::{ReferenceContext, ReferenceLanguage};
use crate::preview::{lexical::*, PreviewLanguage};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LexicalContract {
    kernel: String,
    snapshot: String,
    segments: String,
    max_new_lexemes: usize,
    max_new_senses: usize,
    max_depth: usize,
    literal_phone_limit: usize,
    dictionary_birth_phone_limit: usize,
    productive_phone_limit: usize,
    complete_word_phone_limit: usize,
    sentence_byte_limit: usize,
    sentence_word_limit: usize,
    analysis_checks_per_phrase: usize,
}
impl LexicalContract {
    pub fn current() -> Self {
        Self {
            kernel: KERNEL.into(),
            snapshot: SNAPSHOT.into(),
            segments: "telysta-segments.v2".into(),
            max_new_lexemes: MAX_LEXEMES,
            max_new_senses: MAX_SENSES,
            max_depth: MAX_DEPTH,
            literal_phone_limit: 32,
            dictionary_birth_phone_limit: 128,
            productive_phone_limit: 256,
            complete_word_phone_limit: 258,
            sentence_byte_limit: 2048,
            sentence_word_limit: 7,
            analysis_checks_per_phrase: ANALYSIS_BUDGET,
        }
    }
    pub fn validate(&self) -> Result<(), FiniteError> {
        if self != &Self::current() {
            return Err(invalid("unsupported lexical contract"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub(super) enum HeadState {
    Bootstrap(PreviewLanguage),
    Lexical {
        language: Box<LexicalLanguage>,
        contract: LexicalContract,
    },
    Reference {
        language: Box<ReferenceLanguage>,
        lexical_contract: LexicalContract,
        contract: Box<ReferenceContract>,
    },
}
impl HeadState {
    pub(super) fn bootstrap(&self) -> &PreviewLanguage {
        match self {
            Self::Bootstrap(base) => base,
            Self::Lexical { language, .. } => language.bootstrap(),
            Self::Reference { language, .. } => language.lexical_component().bootstrap(),
        }
    }
    pub(super) fn lexical(&self) -> Option<&LexicalLanguage> {
        match self {
            Self::Lexical { language, .. } => Some(language),
            Self::Reference { language, .. } => Some(language.lexical_component()),
            _ => None,
        }
    }
    pub(super) fn contract(&self) -> Option<&LexicalContract> {
        match self {
            Self::Lexical { contract, .. } => Some(contract),
            Self::Reference {
                lexical_contract, ..
            } => Some(lexical_contract),
            _ => None,
        }
    }
    pub(super) fn reference(&self) -> Option<&ReferenceLanguage> {
        match self {
            Self::Reference { language, .. } => Some(language),
            _ => None,
        }
    }
    pub(super) fn reference_contract(&self) -> Option<&ReferenceContract> {
        match self {
            Self::Reference { contract, .. } => Some(contract),
            _ => None,
        }
    }
    pub(super) fn proof_schema(&self, deps: &DependencyLock) -> Result<&'static str, FiniteError> {
        if self.reference().is_some() {
            Ok(PROOF_SCHEMA_V5)
        } else if self.lexical().is_some() {
            Ok(PROOF_SCHEMA_V4)
        } else {
            deps.state_proof_schema()
        }
    }
    pub(super) fn semantic(
        &self,
        project: &crate::execution_identity::ProjectId,
        id: &LanguageId,
        root: &RootSpec,
    ) -> Result<(FiniteStateSemanticHash, String), FiniteError> {
        if let Self::Reference {
            language,
            lexical_contract,
            contract,
        } = self
        {
            validate_root_materialization(root, self.bootstrap())?;
            #[derive(Serialize)]
            #[serde(rename_all = "camelCase")]
            struct Materialization<'a> {
                schema_version: &'static str,
                lexical_contract: &'a LexicalContract,
                reference_contract: &'a ReferenceContract,
                reference: &'a str,
            }
            let report = language.materialization_report(&[])?;
            let materialization = json(&Materialization {
                schema_version: "telysta-finite-materialization-proof.v5",
                lexical_contract,
                reference_contract: contract,
                reference: report.json(),
            });
            #[derive(Serialize)]
            #[serde(rename_all = "camelCase")]
            struct State<'a> {
                project_id: &'a crate::execution_identity::ProjectId,
                language_id: &'a LanguageId,
                root_spec: &'a RootSpec,
                materialization: &'a str,
            }
            return Ok((
                FiniteStateSemanticHash::parse(domain(
                    "telysta-finite-state-semantic.v5",
                    &State {
                        project_id: project,
                        language_id: id,
                        root_spec: root,
                        materialization: &materialization,
                    },
                ))?,
                materialization,
            ));
        }
        let Some(lexical) = self.lexical() else {
            return semantic(project, id, root, self.bootstrap());
        };
        validate_root_materialization(root, self.bootstrap())?;
        let bootstrap = lexical.bootstrap_materialization().json();
        let report = lexical.materialization_report(&[])?;
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Materialization<'a> {
            schema_version: &'static str,
            lexical_contract: &'a LexicalContract,
            bootstrap: &'a str,
            lexical: &'a str,
        }
        let materialization = json(&Materialization {
            schema_version: "telysta-finite-materialization-proof.v4",
            lexical_contract: self.contract().expect("lexical state"),
            bootstrap,
            lexical: report.json(),
        });
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct State<'a> {
            project_id: &'a crate::execution_identity::ProjectId,
            language_id: &'a LanguageId,
            root_spec: &'a RootSpec,
            materialization: &'a str,
        }
        Ok((
            FiniteStateSemanticHash::parse(domain(
                "telysta-finite-state-semantic.v4",
                &State {
                    project_id: project,
                    language_id: id,
                    root_spec: root,
                    materialization: &materialization,
                },
            ))?,
            materialization,
        ))
    }
    pub(super) fn execute(
        prior: Option<&FiniteProject>,
        action: &LanguageAction,
    ) -> Result<(Self, RunEvidence), FiniteError> {
        let point = || -> Result<FormationPoint, FiniteError> {
            let p = prior.ok_or_else(|| invalid("lexical action requires existing root"))?;
            Ok(FormationPoint {
                head: p.head().clone(),
                branch: p.active_branch(),
            })
        };
        let current = prior.map(|p| &p.states[p.head()]);
        if let LanguageAction::EnableReference { spec, pronouns } = action {
            spec.validate()?;
            let state =
                current.ok_or_else(|| invalid("Reference requires existing lexical head"))?;
            if state.reference().is_some() {
                return Err(invalid("Reference already enabled at this head"));
            }
            let language = state
                .lexical()
                .ok_or(LexicalError::LexicalLayerNotEnabled)?;
            check_reservations(prior.expect("actual parent"), action)?;
            return Ok((
                Self::Reference {
                    language: Box::new(ReferenceLanguage::enable(
                        prior.expect("parent").project_id().clone(),
                        language.clone(),
                        point()?,
                        pronouns.clone(),
                    )?),
                    lexical_contract: state.contract().expect("lexical contract").clone(),
                    contract: Box::new(spec.clone()),
                },
                RunEvidence::deterministic(),
            ));
        }
        if let LanguageAction::EnableLexicon { spec } = action {
            spec.validate()?;
            let state = current.ok_or_else(|| invalid("cannot enable lexicon before root"))?;
            if state.lexical().is_some() {
                return Err(invalid("lexical layer already enabled at this head"));
            }
            let p = prior.expect("existing parent");
            return Ok((
                Self::Lexical {
                    language: Box::new(LexicalLanguage::enable(
                        p.language_id().clone(),
                        state.bootstrap().clone(),
                        point()?,
                    )?),
                    contract: spec.clone(),
                },
                RunEvidence::deterministic(),
            ));
        }
        if let Some(Self::Reference {
            language,
            lexical_contract,
            contract,
        }) = current
        {
            let next = match action {
                LanguageAction::CoinName { request } => {
                    check_reservations(prior.expect("parent"), action)?;
                    language.coin_name(point()?, request.clone())?
                }
                LanguageAction::SetDeicticWords { pair } => {
                    check_reservations(prior.expect("parent"), action)?;
                    language.set_deictic_words(point()?, pair.clone())?
                }
                LanguageAction::CoinNoun { request } => {
                    check_reservations(prior.expect("parent"), action)?;
                    language.coin_noun(point()?, request.clone())?
                }
                LanguageAction::AddNounSense { request } => {
                    check_reservations(prior.expect("parent"), action)?;
                    language.add_noun_sense(point()?, request.clone())?
                }
                LanguageAction::AppendSoundChanges { changes } => language.evolve(
                    changes,
                    language.lexical_component().bootstrap().spelling_mode(),
                )?,
                LanguageAction::SetSpelling { spelling } => language.evolve(&[], *spelling)?,
                _ => return Err(invalid("invalid Reference language action")),
            };
            return Ok((
                Self::Reference {
                    language: Box::new(next),
                    lexical_contract: lexical_contract.clone(),
                    contract: contract.clone(),
                },
                RunEvidence::deterministic(),
            ));
        }
        if matches!(
            action,
            LanguageAction::CoinName { .. } | LanguageAction::SetDeicticWords { .. }
        ) {
            return Err(invalid("Reference layer is not enabled"));
        }
        if let Some(Self::Lexical { language, contract }) = current {
            let next = match action {
                LanguageAction::CoinNoun { request } => {
                    check_reservations(prior.expect("parent"), action)?;
                    language.coin_noun(point()?, request.clone())?
                }
                LanguageAction::AddNounSense { request } => {
                    check_reservations(prior.expect("parent"), action)?;
                    language.add_noun_sense(point()?, request.clone())?
                }
                LanguageAction::AppendSoundChanges { changes } => {
                    if changes.is_empty() {
                        return Err(invalid("empty sound-change append"));
                    }
                    language.evolve(changes, language.bootstrap().spelling_mode())?
                }
                LanguageAction::SetSpelling { spelling } => language.evolve(&[], *spelling)?,
                _ => return Err(invalid("root must occur exactly once at history start")),
            };
            return Ok((
                Self::Lexical {
                    language: Box::new(next),
                    contract: contract.clone(),
                },
                RunEvidence::deterministic(),
            ));
        }
        if matches!(
            action,
            LanguageAction::CoinNoun { .. } | LanguageAction::AddNounSense { .. }
        ) {
            return Err(LexicalError::LexicalLayerNotEnabled.into());
        }
        let (base, evidence) =
            super::transaction::execute_action(current.map(Self::bootstrap), action)?;
        Ok((Self::Bootstrap(base), evidence))
    }
    pub(super) fn evaluate(
        &self,
        input: &SampleInput,
        source: bool,
        context: Option<&ReferenceContext>,
    ) -> Result<SampleEvaluation, FiniteError> {
        if let Some(language) = self.reference() {
            let empty = ReferenceContext::new(
                language.project_id().clone(),
                &[],
                crate::preview::lexical::reference::ContextInput {
                    speaker: None,
                    addressee: None,
                    names: vec![],
                },
            )?;
            let context = context.unwrap_or(&empty);
            let result = match input {
                SampleInput::MeaningRequest { meaning } => language.realize(
                    &language.adapt_meaning(&language.lexical_component().adapt_meaning(meaning)),
                    context,
                ),
                SampleInput::LexicalMeaningRequest { meaning } => {
                    language.realize(&language.adapt_meaning(meaning), context)
                }
                SampleInput::ReferenceMeaningRequest { meaning, .. } => {
                    language.realize(meaning, context)
                }
                SampleInput::SurfaceText { text }
                | SampleInput::ReferenceSurfaceText { text, .. } => {
                    if text.len() > 1_048_576 {
                        return Err(invalid("surface sample exceeds artifact limit"));
                    }
                    language.analyze(text, context)
                }
            };
            return match result {
                Ok(u) => Ok(SampleEvaluation::Accepted {
                    evidence_json: json(&u),
                }),
                Err(e) if source && !input.is_surface() => Err(e.into()),
                Err(e) => Ok(SampleEvaluation::Gap {
                    code: e.try_into()?,
                }),
            };
        }
        if input.context_input().is_some() {
            if source && !input.is_surface() {
                return Err(invalid("Reference meaning source requires active layer"));
            }
            return Ok(SampleEvaluation::Gap {
                code: SampleGap::ReferenceLayerNotEnabled,
            });
        }
        let Some(language) = self.lexical() else {
            if matches!(input, SampleInput::LexicalMeaningRequest { .. }) {
                if source {
                    return Err(LexicalError::LexicalLayerNotEnabled.into());
                }
                return Ok(SampleEvaluation::Gap {
                    code: SampleGap::LexicalLayerNotEnabled,
                });
            }
            return evaluate(input, self.bootstrap());
        };
        let result = match input {
            SampleInput::MeaningRequest { meaning } => {
                language.realize(&language.adapt_meaning(meaning))
            }
            SampleInput::LexicalMeaningRequest { meaning } => language.realize(meaning),
            SampleInput::SurfaceText { text } => {
                if text.len() > 1_048_576 {
                    return Err(invalid("surface sample exceeds finite artifact limit"));
                }
                language.analyze(text)
            }
            SampleInput::ReferenceSurfaceText { .. }
            | SampleInput::ReferenceMeaningRequest { .. } => {
                unreachable!("handled Reference input")
            }
        };
        match result {
            Ok(u) => Ok(SampleEvaluation::Accepted {
                evidence_json: json(&u),
            }),
            Err(e) if source && !matches!(input, SampleInput::SurfaceText { .. }) => Err(e.into()),
            Err(e) => Ok(SampleEvaluation::Gap {
                code: e.try_into()?,
            }),
        }
    }
}

/// Reservations are chronological and project-global, including inactive and
/// pre-fork histories. No branch switch can release an ID or reset capacity.
fn check_reservations(project: &FiniteProject, action: &LanguageAction) -> Result<(), FiniteError> {
    let mut owners = BTreeSet::new();
    let mut senses = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut pronouns = BTreeSet::new();
    let mut all = BTreeSet::new();
    for action in project
        .revisions()
        .iter()
        .map(|r| &r.action)
        .chain(std::iter::once(action))
    {
        match action {
            LanguageAction::CoinNoun { request } => {
                if !owners.insert(request.lexeme_id.clone())
                    || !all.insert(request.lexeme_id.clone())
                    || !senses.insert(request.sense_id.clone())
                {
                    return Err(LexicalError::IdAlreadyUsed.into());
                }
            }
            LanguageAction::CoinName { request } => {
                if !names.insert(request.id.clone()) || !all.insert(request.id.clone()) {
                    return Err(LexicalError::IdAlreadyUsed.into());
                }
            }
            LanguageAction::EnableReference {
                pronouns: Some(pair),
                ..
            }
            | LanguageAction::SetDeicticWords { pair: Some(pair) } => {
                for word in [&pair.speaker, &pair.addressee] {
                    if !pronouns.insert(word.id.clone()) || !all.insert(word.id.clone()) {
                        return Err(LexicalError::IdAlreadyUsed.into());
                    }
                }
            }
            LanguageAction::AddNounSense { request } => {
                if !senses.insert(request.id.clone()) {
                    return Err(LexicalError::IdAlreadyUsed.into());
                }
            }
            _ => {}
        }
    }
    if owners.len() > MAX_LEXEMES
        || senses.len() > MAX_SENSES
        || names.len() > crate::preview::lexical::reference::MAX_NAMES
        || pronouns.len() > crate::preview::lexical::reference::MAX_PRONOUNS
    {
        return Err(LexicalError::Capacity.into());
    }
    Ok(())
}
