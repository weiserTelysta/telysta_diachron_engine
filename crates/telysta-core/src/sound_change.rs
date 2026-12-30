//! Simultaneous step sound-change execution and exact `StepCorrespondence` provenance (`A02`, `C02`, `C07`, `C21`).

use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::id::{EventId, RuleId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Class of a segment transformation within a single sound-change step (`C07`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CorrespondenceKind {
    Preserved,
    Replaced,
    Deleted,
    Epenthetic,
    Coalesced,
    Duplicated,
}

/// Exact input-position to output-position mapping for one step (`A02` / `C07`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StepCorrespondence {
    pub kind: CorrespondenceKind,
    pub input_positions: Vec<usize>,
    pub output_positions: Vec<usize>,
    pub input_segments: Vec<String>,
    pub output_segments: Vec<String>,
}

/// Explicit reason why a rule did not trigger on a given word or position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NonMatchReason {
    NoTargetSegment,
    ContextUnsatisfied,
    SkippedByHistoricalAnchor,
    SkippedByRuleException,
    PausedByBrokenDraft,
    PausedByConflictingInputOverride,
}

/// Outcome of executing a single sound-change step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StepResult {
    pub rule_id: RuleId,
    pub event_id: EventId,
    pub input: Vec<String>,
    pub output: Vec<String>,
    pub changed_input_indices: Vec<usize>,
    pub correspondences: Vec<StepCorrespondence>,
    pub non_match_reason: Option<NonMatchReason>,
}

/// Environment pattern on the left or right of a target span.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ContextMatcher {
    /// No restriction on this side.
    Any,
    /// Must be at word boundary (`#`).
    WordBoundary,
    /// Must be strictly inside the word and match one of the listed segments (e.g. class `V`).
    SegmentClass {
        class_name: String,
        members: BTreeSet<String>,
    },
    /// Must match an exact segment literal.
    Literal { segment: String },
}

impl ContextMatcher {
    pub fn matches_left(&self, input: &[String], start_idx: usize) -> bool {
        match self {
            Self::Any => true,
            Self::WordBoundary => start_idx == 0,
            Self::SegmentClass { members, .. } => {
                start_idx > 0 && members.contains(&input[start_idx - 1])
            }
            Self::Literal { segment } => start_idx > 0 && input[start_idx - 1] == *segment,
        }
    }

    pub fn matches_right(&self, input: &[String], end_exclusive: usize) -> bool {
        match self {
            Self::Any => true,
            Self::WordBoundary => end_exclusive == input.len(),
            Self::SegmentClass { members, .. } => {
                end_exclusive < input.len() && members.contains(&input[end_exclusive])
            }
            Self::Literal { segment } => {
                end_exclusive < input.len() && input[end_exclusive] == *segment
            }
        }
    }
}

/// A deterministic, simultaneous-application sound-change rule supporting
/// replacement (`[p] -> [b]`), deletion (`[p] -> []`), coalescence (`[a, i] -> [eː]`),
/// duplication (`[a] -> [a, a]`), and epenthesis (`[] -> [j] / left _ right`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundChangeRule {
    pub id: RuleId,
    pub event_id: EventId,
    pub description: String,
    pub target: Vec<String>,
    pub replacement: Vec<String>,
    pub left: ContextMatcher,
    pub right: ContextMatcher,
}

impl SoundChangeRule {
    /// Convenience constructor for the canonical `Apa` intervocalic voicing rule `p -> b / V _ V`.
    pub fn intervocalic_voicing(
        id: RuleId,
        event_id: EventId,
        vowels: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        let members: BTreeSet<String> = vowels.into_iter().map(Into::into).collect();
        let vowel_matcher = ContextMatcher::SegmentClass {
            class_name: "V".into(),
            members,
        };
        Self {
            id,
            event_id,
            description: "p -> b / V _ V".into(),
            target: vec!["p".into()],
            replacement: vec!["b".into()],
            left: vowel_matcher.clone(),
            right: vowel_matcher,
        }
    }

    /// Minimal syntax parser for rules of the form `a b -> c / L _ R` where `L` and `R` can be
    /// `V` (from `vowels`), `#` (word boundary), `*` (any), or a literal segment, and `0` denotes empty.
    pub fn parse_minimal(
        id: RuleId,
        event_id: EventId,
        source: &str,
        vowels: &BTreeSet<String>,
    ) -> Result<Self, Diagnostic> {
        let trimmed = source.trim();
        let (core, env_part) = trimmed.split_once('/').ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "missing_slash")
        })?;
        let (lhs, rhs) = core.split_once("->").ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "missing_arrow")
        })?;
        let (left_raw, right_raw) = env_part.split_once('_').ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "missing_underscore")
        })?;

        let parse_seq = |s: &str| -> Result<Vec<String>, Diagnostic> {
            if s.contains(',') {
                return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "unsupported_comma_class_in_minimal_rule"));
            }
            let tokens: Vec<String> = s.split_whitespace().map(str::to_string).collect();
            if tokens.is_empty() {
                return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "empty_rule_side"));
            }
            if tokens.len() == 1 && (tokens[0] == "0" || tokens[0] == "∅") {
                return Ok(Vec::new());
            }
            Ok(tokens)
        };

        let parse_ctx = |raw: &str| -> Result<ContextMatcher, Diagnostic> {
            let t = raw.trim();
            if t.contains(',') {
                return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "unsupported_comma_context_in_minimal_rule"));
            }
            if t.is_empty() || t == "*" {
                Ok(ContextMatcher::Any)
            } else if t == "#" {
                Ok(ContextMatcher::WordBoundary)
            } else if t == "V" {
                if vowels.is_empty() {
                    return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                        .with_param("detail", "empty_vowel_class"));
                }
                Ok(ContextMatcher::SegmentClass {
                    class_name: "V".into(),
                    members: vowels.clone(),
                })
            } else if !t.contains(char::is_whitespace) {
                Ok(ContextMatcher::Literal {
                    segment: t.to_string(),
                })
            } else {
                Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "invalid_context"))
            }
        };

        let target = parse_seq(lhs)?;
        let replacement = parse_seq(rhs)?;
        if target.is_empty() && replacement.is_empty() {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "empty_target_and_replacement"));
        }
        let left = parse_ctx(left_raw)?;
        let right = parse_ctx(right_raw)?;

        Ok(Self {
            id,
            event_id,
            description: trimmed.to_string(),
            target,
            replacement,
            left,
            right,
        })
    }

    /// Execute the rule simultaneously against `input` (context is ALWAYS inspected on pre-step `input`,
    /// never mutated left-to-right output).
    pub fn apply(&self, input: &[String]) -> StepResult {
        if self.target.is_empty() {
            return self.apply_epenthesis(input);
        }

        let tlen = self.target.len();
        let mut saw_target = false;
        let mut match_starts: Vec<usize> = Vec::new();

        // Phase 1: Locate non-overlapping simultaneous matches against unmodified `input`.
        let mut i = 0usize;
        while i + tlen <= input.len() {
            if input[i..i + tlen] == self.target[..] {
                saw_target = true;
                if self.left.matches_left(input, i) && self.right.matches_right(input, i + tlen) {
                    match_starts.push(i);
                    i += tlen;
                    continue;
                }
            }
            i += 1;
        }

        // Phase 2: Materialize output & exact correspondences.
        let mut output: Vec<String> = Vec::new();
        let mut changed_input_indices: Vec<usize> = Vec::new();
        let mut correspondences: Vec<StepCorrespondence> = Vec::new();

        let mut cursor = 0usize;
        let mut match_iter = match_starts.iter().copied().peekable();

        while cursor < input.len() {
            if match_iter.peek() == Some(&cursor) {
                match_iter.next();
                let in_positions: Vec<usize> = (cursor..cursor + tlen).collect();
                let in_segments: Vec<String> = input[cursor..cursor + tlen].to_vec();
                let out_start = output.len();
                output.extend(self.replacement.iter().cloned());
                let out_positions: Vec<usize> = (out_start..output.len()).collect();

                let kind = if self.replacement.is_empty() {
                    CorrespondenceKind::Deleted
                } else if tlen > 1 && self.replacement.len() == 1 {
                    CorrespondenceKind::Coalesced
                } else if tlen == 1 && self.replacement.len() > 1 {
                    CorrespondenceKind::Duplicated
                } else {
                    CorrespondenceKind::Replaced
                };

                if in_segments != self.replacement {
                    changed_input_indices.extend(in_positions.iter().copied());
                }

                correspondences.push(StepCorrespondence {
                    kind,
                    input_positions: in_positions,
                    output_positions: out_positions,
                    input_segments: in_segments,
                    output_segments: self.replacement.clone(),
                });
                cursor += tlen;
            } else {
                let out_pos = output.len();
                let seg = input[cursor].clone();
                output.push(seg.clone());
                correspondences.push(StepCorrespondence {
                    kind: CorrespondenceKind::Preserved,
                    input_positions: vec![cursor],
                    output_positions: vec![out_pos],
                    input_segments: vec![seg.clone()],
                    output_segments: vec![seg],
                });
                cursor += 1;
            }
        }

        let non_match_reason = if !match_starts.is_empty() {
            None
        } else if !saw_target {
            Some(NonMatchReason::NoTargetSegment)
        } else {
            Some(NonMatchReason::ContextUnsatisfied)
        };

        StepResult {
            rule_id: self.id.clone(),
            event_id: self.event_id.clone(),
            input: input.to_vec(),
            output,
            changed_input_indices,
            correspondences,
            non_match_reason,
        }
    }

    fn apply_epenthesis(&self, input: &[String]) -> StepResult {
        let mut output: Vec<String> = Vec::new();
        let mut correspondences: Vec<StepCorrespondence> = Vec::new();
        let mut matched = false;

        for boundary in 0..=input.len() {
            if self.left.matches_left(input, boundary) && self.right.matches_right(input, boundary)
            {
                matched = true;
                let out_start = output.len();
                output.extend(self.replacement.iter().cloned());
                let out_positions: Vec<usize> = (out_start..output.len()).collect();
                correspondences.push(StepCorrespondence {
                    kind: CorrespondenceKind::Epenthetic,
                    input_positions: Vec::new(),
                    output_positions: out_positions,
                    input_segments: Vec::new(),
                    output_segments: self.replacement.clone(),
                });
            }
            if boundary < input.len() {
                let out_pos = output.len();
                let seg = input[boundary].clone();
                output.push(seg.clone());
                correspondences.push(StepCorrespondence {
                    kind: CorrespondenceKind::Preserved,
                    input_positions: vec![boundary],
                    output_positions: vec![out_pos],
                    input_segments: vec![seg.clone()],
                    output_segments: vec![seg],
                });
            }
        }

        StepResult {
            rule_id: self.id.clone(),
            event_id: self.event_id.clone(),
            input: input.to_vec(),
            output,
            changed_input_indices: Vec::new(),
            correspondences,
            non_match_reason: (!matched).then_some(NonMatchReason::ContextUnsatisfied),
        }
    }
}
