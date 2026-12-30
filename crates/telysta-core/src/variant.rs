//! Orthogonal design-variant layer: `WorkingDraft`, `FormalRevision A`, and at most one
//! `TempCandidate B` with stale-base adopt guard (`A03`, `C04`, `C10`, `C12`).

use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::id::{CandidateId, EventId, RevisionId, RuleId};
use crate::sound_change::SoundChangeRule;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// An isolated working draft of a rule (`C10`).
/// Broken syntax is ALWAYS preserved without mutating or erasing the last valid formal rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleWorkingDraft {
    pub rule_id: RuleId,
    pub event_id: EventId,
    pub raw_source: String,
    pub last_valid_rule: Option<SoundChangeRule>,
    pub parse_error: Option<Diagnostic>,
}

/// Resolution of what rule is executable when a working draft exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftResolution {
    ParsedDraft(SoundChangeRule),
    FallbackToLastValid {
        rule: SoundChangeRule,
        draft_error: Diagnostic,
    },
    PausedNoValidRule {
        draft_error: Diagnostic,
    },
}

impl RuleWorkingDraft {
    pub fn edit(
        rule_id: RuleId,
        event_id: EventId,
        raw_source: impl Into<String>,
        last_valid_rule: Option<SoundChangeRule>,
        vowels: &BTreeSet<String>,
    ) -> Self {
        let raw_source = raw_source.into();
        match SoundChangeRule::parse_minimal(rule_id.clone(), event_id.clone(), &raw_source, vowels)
        {
            Ok(parsed) => Self {
                rule_id,
                event_id,
                raw_source,
                last_valid_rule: Some(parsed),
                parse_error: None,
            },
            Err(err) => Self {
                rule_id,
                event_id,
                raw_source,
                last_valid_rule,
                parse_error: Some(err),
            },
        }
    }

    /// Resolve executable rule cleanly without panicking or fabricating output (`C10`).
    pub fn resolve(&self, vowels: &BTreeSet<String>) -> DraftResolution {
        match SoundChangeRule::parse_minimal(
            self.rule_id.clone(),
            self.event_id.clone(),
            &self.raw_source,
            vowels,
        ) {
            Ok(rule) => DraftResolution::ParsedDraft(rule),
            Err(err) => match &self.last_valid_rule {
                Some(valid) => DraftResolution::FallbackToLastValid {
                    rule: valid.clone(),
                    draft_error: err,
                },
                None => DraftResolution::PausedNoValidRule { draft_error: err },
            },
        }
    }
}

/// Rule execution state inside a design variant (e.g., enabled in Formal A, paused in Temp B).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantRuleSet {
    pub rules: Vec<SoundChangeRule>,
    pub paused_events: BTreeSet<EventId>,
}

impl VariantRuleSet {
    pub fn is_event_active(&self, event_id: &EventId) -> bool {
        !self.paused_events.contains(event_id)
    }

    pub fn active_rule_for_event(&self, event_id: &EventId) -> Option<&SoundChangeRule> {
        if !self.is_event_active(event_id) {
            return None;
        }
        self.rules.iter().find(|r| &r.event_id == event_id)
    }
}

/// Formal adopted variant A + at most one temporary exploratory candidate B (`A03`, `C04`, `C12`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TempCandidate {
    pub id: CandidateId,
    pub label: String,
    pub base_revision: RevisionId,
    pub ruleset: VariantRuleSet,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignVariantWorkspace {
    pub formal_revision: RevisionId,
    pub formal_a: VariantRuleSet,
    pub temp_b: Option<TempCandidate>,
}

impl DesignVariantWorkspace {
    pub fn new(formal_revision: RevisionId, formal_a: VariantRuleSet) -> Self {
        Self {
            formal_revision,
            formal_a,
            temp_b: None,
        }
    }

    /// Create or replace the single temporary candidate B pinned to the current formal revision.
    pub fn start_temp_b(
        &mut self,
        id: CandidateId,
        label: impl Into<String>,
        ruleset: VariantRuleSet,
    ) {
        self.temp_b = Some(TempCandidate {
            id,
            label: label.into(),
            base_revision: self.formal_revision.clone(),
            ruleset,
        });
    }

    /// Discard temporary candidate B without touching Formal A or creating any lect/branch (`C04`).
    pub fn discard_temp_b(&mut self) -> bool {
        self.temp_b.take().is_some()
    }

    /// Simulate Formal A advancing to a newer revision independently (making any older Temp B stale).
    pub fn advance_formal_revision(&mut self, next_revision: RevisionId, next_a: VariantRuleSet) {
        self.formal_revision = next_revision;
        self.formal_a = next_a;
    }

    /// Adopt Temp B into Formal A ONLY if its `base_revision` still matches `formal_revision` (`C12`).
    pub fn adopt_temp_b(&mut self, new_formal_revision: RevisionId) -> Result<(), Diagnostic> {
        let Some(candidate) = self.temp_b.as_ref() else {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("reason", "no_temp_candidate"));
        };
        if candidate.base_revision != self.formal_revision {
            return Err(Diagnostic::error(DiagnosticCode::StalePreviewRejected)
                .with_param("candidateBase", candidate.base_revision.as_str())
                .with_param("currentFormal", self.formal_revision.as_str()));
        }
        let adopted = self.temp_b.take().expect("checked above");
        self.formal_a = adopted.ruleset;
        self.formal_revision = new_formal_revision;
        Ok(())
    }
}
