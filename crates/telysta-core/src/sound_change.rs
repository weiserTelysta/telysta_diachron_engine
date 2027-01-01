//! Simultaneous step sound-change execution, parallel natural-class mappings
//! (e.g. `p,t,k -> b,d,g / V _ V`, `k,g -> t͡ʃ,d͡ʒ / * _ i,e`), bounded multi-step chains,
//! and exact `StepCorrespondence` provenance (`A02`, `C02`, `C07`, `C21`).
//!
//! Locked Engine Invariants (Step 10):
//! 1. **Longest-Match First**: Parallel candidates are tested in descending target-length order
//!    (with deterministic lexicographical tie-break), so prefix overlaps like `t, t s -> d, d z`
//!    never depend on declaration order.
//! 2. **Simultaneous Single-Pass Scanning**: Every single step matches targets and contexts
//!    strictly against the unmodified pre-step `input` snapshot, never re-scanning its own output.
//! 3. **Bounded Chain Execution**: Multi-step derivation enforces `MAX_CHAIN_STEPS` and
//!    `MAX_OUTPUT_SEGMENTS` so exponential duplication cannot hang or exhaust memory.

use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::id::{EventId, RuleId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Maximum number of ordered steps allowed in a single derivation chain.
pub const MAX_CHAIN_STEPS: usize = 128;

/// Maximum segment count allowed in any single word during multi-step derivation.
pub const MAX_OUTPUT_SEGMENTS: usize = 256;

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

/// A deterministic, simultaneous-application sound-change rule supporting:
/// - Single replacement (`p -> b / V _ V`), deletion (`p -> 0 / * _ #`), coalescence (`a i -> eː / * _ *`),
///   duplication (`a -> a a / * _ #`), and epenthesis (`0 -> j / a _ i`);
/// - Parallel natural-class mappings (`p,t,k -> b,d,g / V _ V`, `k,g -> t͡ʃ,d͡ʒ / * _ i,e`),
///   many-to-one mergers/deletions (`p,t,k -> 0 / * _ #`, `p,t,k -> b / * _ *`),
///   and comma-separated context classes (`* _ i,e`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoundChangeRule {
    pub id: RuleId,
    pub event_id: EventId,
    pub description: String,
    pub target: Vec<String>,
    pub replacement: Vec<String>,
    /// Optional parallel mapping pairs `(target_seq, replacement_seq)` for natural-class rules.
    #[serde(default)]
    pub parallel_mappings: Vec<(Vec<String>, Vec<String>)>,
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
            parallel_mappings: Vec::new(),
            left: vowel_matcher.clone(),
            right: vowel_matcher,
        }
    }

    /// Parse single-sequence rules (`a b -> c / L _ R`) and parallel natural-class rules
    /// (`p,t,k -> b,d,g / V _ V`, `k,g -> t͡ʃ,d͡ʒ / * _ i,e`, `p,t,k -> 0 / * _ #`).
    ///
    /// Strictly rejects:
    /// - length mismatch (`p,t,k -> b,d`)
    /// - duplicate parallel LHS target (`p,p -> b,d`)
    /// - mixed epenthesis in parallel rules (`0,p -> j,b`, `p,0 -> b,j`, `0 -> j,w`)
    /// - empty `V` class when `V` is referenced
    /// - no-op `0 -> 0`
    pub fn parse_minimal(
        id: RuleId,
        event_id: EventId,
        source: &str,
        vowels: &BTreeSet<String>,
    ) -> Result<Self, Diagnostic> {
        let trimmed = source.trim();
        let scalar_col = |byte_offset: usize| -> String {
            (trimmed[..byte_offset].chars().count() + 1).to_string()
        };

        let slash_idx = trimmed.find('/').ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "missing_slash")
        })?;
        let core = &trimmed[..slash_idx];
        let env_part = &trimmed[slash_idx + 1..];
        if let Some(extra_slash) = env_part.find('/') {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "multiple_slashes")
                .with_param("col", scalar_col(slash_idx + 1 + extra_slash)));
        }

        let arrow_idx = core.find("->").ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "missing_arrow")
        })?;
        let lhs = &core[..arrow_idx];
        let rhs = &core[arrow_idx + 2..];
        if let Some(extra_arrow) = rhs.find("->") {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "multiple_arrows")
                .with_param("col", scalar_col(arrow_idx + 2 + extra_arrow)));
        }
        if let Some(ctx_arrow) = env_part.find("->") {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "reserved_operator_in_context")
                .with_param("col", scalar_col(slash_idx + 1 + ctx_arrow)));
        }
        if let Some(core_under) = core.find('_') {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "reserved_operator_in_rule")
                .with_param("col", scalar_col(core_under)));
        }

        let under_idx = env_part.find('_').ok_or_else(|| {
            Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "missing_underscore")
        })?;
        let left_raw = &env_part[..under_idx];
        let right_raw = &env_part[under_idx + 1..];
        if let Some(extra_under) = right_raw.find('_') {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "multiple_underscores")
                .with_param(
                    "col",
                    scalar_col(slash_idx + 1 + under_idx + 1 + extra_under),
                ));
        }

        let has_reserved_op =
            |tok: &str| tok.contains("->") || tok.contains('/') || tok.contains('_');

        let parse_seq = |s: &str| -> Result<Vec<String>, Diagnostic> {
            let tokens: Vec<String> = s.split_whitespace().map(str::to_string).collect();
            if tokens.is_empty() {
                return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "empty_rule_side"));
            }
            if tokens.len() == 1 && (tokens[0] == "0" || tokens[0] == "∅") {
                return Ok(Vec::new());
            }
            for tok in &tokens {
                if has_reserved_op(tok) {
                    return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                        .with_param("detail", "reserved_operator_in_segment"));
                }
                if tok == "0" || tok == "∅" {
                    return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                        .with_param("detail", "mixed_zero_in_sequence"));
                }
            }
            Ok(tokens)
        };

        let parse_ctx = |raw: &str| -> Result<ContextMatcher, Diagnostic> {
            let t = raw.trim();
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
            } else if t.contains(',') {
                let mut members = BTreeSet::new();
                for part in t.split(',') {
                    let item = part.trim();
                    if item.is_empty() {
                        return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                            .with_param("detail", "empty_context_class_member"));
                    }
                    if item == "#"
                        || item == "*"
                        || item.contains(char::is_whitespace)
                        || has_reserved_op(item)
                    {
                        return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                            .with_param("detail", "invalid_context"));
                    }
                    if item == "V" {
                        if vowels.is_empty() {
                            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                                .with_param("detail", "empty_vowel_class"));
                        }
                        members.extend(vowels.iter().cloned());
                    } else {
                        members.insert(item.to_string());
                    }
                }
                if members.is_empty() {
                    return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                        .with_param("detail", "empty_context_class"));
                }
                Ok(ContextMatcher::SegmentClass {
                    class_name: t.to_string(),
                    members,
                })
            } else if !t.contains(char::is_whitespace) && !has_reserved_op(t) {
                Ok(ContextMatcher::Literal {
                    segment: t.to_string(),
                })
            } else {
                Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "invalid_context"))
            }
        };

        let left = parse_ctx(left_raw)?;
        let right = parse_ctx(right_raw)?;

        if lhs.contains(',') || rhs.contains(',') {
            let lhs_alts: Vec<Vec<String>> = lhs
                .split(',')
                .map(parse_seq)
                .collect::<Result<Vec<_>, _>>()?;
            let rhs_alts: Vec<Vec<String>> = rhs
                .split(',')
                .map(parse_seq)
                .collect::<Result<Vec<_>, _>>()?;

            // Reject epenthesis (`0` / `∅`) mixed into parallel rules (`0,p -> j,b`, `0 -> j,w`).
            if lhs_alts.iter().any(|seq| seq.is_empty()) {
                return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "mixed_epenthesis_in_parallel_rule"));
            }

            // Reject duplicate LHS target sequences (`p,p -> b,d`) to keep mapping deterministic.
            let mut seen_targets: BTreeSet<Vec<String>> = BTreeSet::new();
            for seq in &lhs_alts {
                if !seen_targets.insert(seq.clone()) {
                    return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                        .with_param("detail", "duplicate_parallel_target"));
                }
            }

            let parallel_mappings: Vec<(Vec<String>, Vec<String>)> = if rhs_alts.len() == 1 {
                lhs_alts
                    .into_iter()
                    .map(|l| (l, rhs_alts[0].clone()))
                    .collect()
            } else if lhs_alts.len() == rhs_alts.len() {
                lhs_alts.into_iter().zip(rhs_alts).collect()
            } else {
                return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                    .with_param("detail", "parallel_class_length_mismatch"));
            };

            let (first_t, first_r) = parallel_mappings.first().cloned().unwrap_or_default();

            return Ok(Self {
                id,
                event_id,
                description: trimmed.to_string(),
                target: first_t,
                replacement: first_r,
                parallel_mappings,
                left,
                right,
            });
        }

        let target = parse_seq(lhs)?;
        let replacement = parse_seq(rhs)?;
        if target.is_empty() && replacement.is_empty() {
            return Err(Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "empty_target_and_replacement"));
        }

        Ok(Self {
            id,
            event_id,
            description: trimmed.to_string(),
            target,
            replacement,
            parallel_mappings: Vec::new(),
            left,
            right,
        })
    }

    /// Execute the rule simultaneously against `input` without an output ceiling.
    /// Production callers that enforce bounded execution (`MAX_OUTPUT_SEGMENTS`) should call
    /// [`SoundChangeRule::apply_bounded`].
    pub fn apply(&self, input: &[String]) -> StepResult {
        self.apply_bounded(input, usize::MAX)
            .expect("unbounded apply cannot exceed usize::MAX")
    }

    /// Execute the rule simultaneously against `input`, verifying the exact projected output
    /// length with checked arithmetic BEFORE allocating output segments or correspondences (`P03`).
    pub fn apply_bounded(
        &self,
        input: &[String],
        max_output_segments: usize,
    ) -> Result<StepResult, Diagnostic> {
        let budget_err = || {
            Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "execution_budget_exceeded")
                .with_param("maxSegments", max_output_segments.to_string())
        };
        if input.len() > max_output_segments {
            return Err(budget_err());
        }
        if self.parallel_mappings.is_empty() && self.target.is_empty() {
            return self.apply_epenthesis_bounded(input, max_output_segments);
        }

        // Engine Invariant 1 (Longest-Match First): sort by descending target length, then
        // lexicographical tie-break so declaration order never changes prefix-overlap results.
        let mut mappings: Vec<(&[String], &[String])> = if self.parallel_mappings.is_empty() {
            vec![(&self.target, &self.replacement)]
        } else {
            self.parallel_mappings
                .iter()
                .map(|(t, r)| (t.as_slice(), r.as_slice()))
                .collect()
        };
        mappings.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(b.0)));

        let mut saw_target = false;
        let mut matches: Vec<(usize, usize, &[String])> = Vec::new();
        let mut projected_len: usize = input.len();

        // Phase 1 (Engine Invariant 2 — Simultaneous Single-Pass): locate non-overlapping
        // matches strictly against unmodified `input` and verify bounded output size pre-alloc.
        let mut i = 0usize;
        while i < input.len() {
            let mut matched_here: Option<(usize, &[String])> = None;
            for &(t_seq, r_seq) in &mappings {
                let tlen = t_seq.len();
                if tlen > 0 && i + tlen <= input.len() && input[i..i + tlen] == *t_seq {
                    saw_target = true;
                    if self.left.matches_left(input, i) && self.right.matches_right(input, i + tlen)
                    {
                        matched_here = Some((tlen, r_seq));
                        break;
                    }
                }
            }
            if let Some((tlen, rep)) = matched_here {
                projected_len = projected_len
                    .checked_sub(tlen)
                    .and_then(|v| v.checked_add(rep.len()))
                    .ok_or_else(budget_err)?;
                if projected_len > max_output_segments {
                    return Err(budget_err());
                }
                matches.push((i, tlen, rep));
                i += tlen;
            } else {
                i += 1;
            }
        }

        // Phase 2: Materialize output & exact correspondences within verified ceiling.
        let mut output: Vec<String> = Vec::with_capacity(projected_len);
        let mut changed_input_indices: Vec<usize> = Vec::new();
        let mut correspondences: Vec<StepCorrespondence> = Vec::with_capacity(input.len());

        let mut cursor = 0usize;
        let mut match_iter = matches.iter().peekable();

        while cursor < input.len() {
            if let Some(&&(m_start, tlen, _)) = match_iter.peek() {
                if m_start == cursor {
                    let (_, _, rep) = match_iter.next().expect("peeked");
                    let in_positions: Vec<usize> = (cursor..cursor + tlen).collect();
                    let in_segments: Vec<String> = input[cursor..cursor + tlen].to_vec();
                    let out_start = output.len();
                    output.extend(rep.iter().cloned());
                    let out_positions: Vec<usize> = (out_start..output.len()).collect();

                    let kind = if rep.is_empty() {
                        CorrespondenceKind::Deleted
                    } else if tlen > 1 && rep.len() == 1 {
                        CorrespondenceKind::Coalesced
                    } else if tlen == 1 && rep.len() > 1 {
                        CorrespondenceKind::Duplicated
                    } else {
                        CorrespondenceKind::Replaced
                    };

                    if in_segments.as_slice() != *rep {
                        changed_input_indices.extend(in_positions.iter().copied());
                    }

                    correspondences.push(StepCorrespondence {
                        kind,
                        input_positions: in_positions,
                        output_positions: out_positions,
                        input_segments: in_segments,
                        output_segments: rep.to_vec(),
                    });
                    cursor += tlen;
                    continue;
                }
            }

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

        let non_match_reason = if !matches.is_empty() {
            None
        } else if !saw_target {
            Some(NonMatchReason::NoTargetSegment)
        } else {
            Some(NonMatchReason::ContextUnsatisfied)
        };

        Ok(StepResult {
            rule_id: self.id.clone(),
            event_id: self.event_id.clone(),
            input: input.to_vec(),
            output,
            changed_input_indices,
            correspondences,
            non_match_reason,
        })
    }

    fn apply_epenthesis_bounded(
        &self,
        input: &[String],
        max_output_segments: usize,
    ) -> Result<StepResult, Diagnostic> {
        let budget_err = || {
            Diagnostic::error(DiagnosticCode::InvalidInput)
                .with_param("detail", "execution_budget_exceeded")
                .with_param("maxSegments", max_output_segments.to_string())
        };

        // Pre-pass: locate matching insertion boundaries and verify total size before allocating output.
        let mut insert_boundaries: Vec<usize> = Vec::new();
        let mut projected_len = input.len();
        for boundary in 0..=input.len() {
            if self.left.matches_left(input, boundary) && self.right.matches_right(input, boundary)
            {
                projected_len = projected_len
                    .checked_add(self.replacement.len())
                    .ok_or_else(budget_err)?;
                if projected_len > max_output_segments {
                    return Err(budget_err());
                }
                insert_boundaries.push(boundary);
            }
        }

        let matched = !insert_boundaries.is_empty();
        let mut output: Vec<String> = Vec::with_capacity(projected_len);
        let mut correspondences: Vec<StepCorrespondence> =
            Vec::with_capacity(input.len() + insert_boundaries.len());
        let mut ins_iter = insert_boundaries.iter().copied().peekable();

        for boundary in 0..=input.len() {
            if ins_iter.peek() == Some(&boundary) {
                ins_iter.next();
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

        Ok(StepResult {
            rule_id: self.id.clone(),
            event_id: self.event_id.clone(),
            input: input.to_vec(),
            output,
            changed_input_indices: Vec::new(),
            correspondences,
            non_match_reason: (!matched).then_some(NonMatchReason::ContextUnsatisfied),
        })
    }
}

/// Ordered multi-step diachronic derivation result for a single word.
///
/// NOTE: For full project historical evaluation honoring `FormationAnchor`, `RuleException`,
/// `DisplayOverride`, and `InputOverride`, always use `choices::evaluate_entry_in_stage`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChainDerivation {
    pub initial: Vec<String>,
    pub final_output: Vec<String>,
    pub changed: bool,
    pub steps: Vec<StepResult>,
    /// True when execution stopped early because `MAX_CHAIN_STEPS` or `MAX_OUTPUT_SEGMENTS` was hit.
    pub truncated_by_budget: bool,
}

/// Applies an ordered sequence of sound-change rules (`Rule 1 -> Rule 2 -> ...`) with explicit
/// `MAX_CHAIN_STEPS` and `MAX_OUTPUT_SEGMENTS` pre-allocation budget protection.
pub fn apply_diachronic_chain(rules: &[SoundChangeRule], input: &[String]) -> ChainDerivation {
    let mut current = input.to_vec();
    let mut steps = Vec::with_capacity(rules.len().min(MAX_CHAIN_STEPS));
    let mut truncated_by_budget = false;

    for (idx, rule) in rules.iter().enumerate() {
        if idx >= MAX_CHAIN_STEPS || current.len() > MAX_OUTPUT_SEGMENTS {
            truncated_by_budget = true;
            break;
        }
        let Ok(step) = rule.apply_bounded(&current, MAX_OUTPUT_SEGMENTS) else {
            truncated_by_budget = true;
            break;
        };
        current = step.output.clone();
        steps.push(step);
    }

    let changed = current != input;
    ChainDerivation {
        initial: input.to_vec(),
        final_output: current,
        changed,
        steps,
        truncated_by_budget,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vowels() -> BTreeSet<String> {
        ["a", "e", "i", "o", "u"]
            .into_iter()
            .map(str::to_string)
            .collect()
    }

    fn segs(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    fn parse(id: &str, src: &str) -> SoundChangeRule {
        SoundChangeRule::parse_minimal(
            RuleId::new(format!("rul_{id}")).unwrap(),
            EventId::new(format!("evt_{id}")).unwrap(),
            src,
            &vowels(),
        )
        .unwrap()
    }

    #[test]
    fn step10_kapa_traces_distinct_intermediate_steps_in_both_orders() {
        let voicing = parse("v", "p,t,k -> b,d,g / V _ V");
        let pal = parse("p", "k -> t͡ʃ / * _ a");

        let word = segs(&["k", "a", "p", "a"]);

        let v_then_p = apply_diachronic_chain(&[voicing.clone(), pal.clone()], &word);
        assert_eq!(v_then_p.steps[0].output, segs(&["k", "a", "b", "a"]));
        assert_eq!(v_then_p.final_output, segs(&["t͡ʃ", "a", "b", "a"]));

        let p_then_v = apply_diachronic_chain(&[pal, voicing], &word);
        assert_eq!(p_then_v.steps[0].output, segs(&["t͡ʃ", "a", "p", "a"]));
        assert_eq!(p_then_v.final_output, segs(&["t͡ʃ", "a", "b", "a"]));
    }

    #[test]
    fn step10_aki_proves_true_order_sensitivity() {
        let voicing = parse("voice", "p,t,k -> b,d,g / V _ V");
        let pal = parse("pal", "k,g -> t͡ʃ,d͡ʒ / * _ i,e");
        let word = segs(&["a", "k", "i"]);

        // Order A: Voicing first -> /agi/ -> Palatalization -> /ad͡ʒi/
        let v_first = apply_diachronic_chain(&[voicing.clone(), pal.clone()], &word);
        assert_eq!(v_first.steps[0].output, segs(&["a", "g", "i"]));
        assert_eq!(v_first.final_output, segs(&["a", "d͡ʒ", "i"]));

        // Order B: Palatalization first -> /at͡ʃi/ -> Voicing (no k left) -> /at͡ʃi/
        let p_first = apply_diachronic_chain(&[pal, voicing], &word);
        assert_eq!(p_first.steps[0].output, segs(&["a", "t͡ʃ", "i"]));
        assert_eq!(p_first.final_output, segs(&["a", "t͡ʃ", "i"]));
        assert_ne!(v_first.final_output, p_first.final_output);
    }

    #[test]
    fn step10_apa_distinguishes_feeding_counterfeeding_and_simultaneous() {
        let p_to_b = parse("pb", "p -> b / V _ V");
        let b_to_v = parse("bv", "b -> v / V _ V");
        let simultaneous = parse("sim", "p,b -> b,v / V _ V");
        let word = segs(&["a", "p", "a"]);

        // Feeding: p->b then b->v => /ava/
        let feeding = apply_diachronic_chain(&[p_to_b.clone(), b_to_v.clone()], &word);
        assert_eq!(feeding.final_output, segs(&["a", "v", "a"]));

        // Counter-feeding: b->v then p->b => /aba/
        let counter = apply_diachronic_chain(&[b_to_v, p_to_b], &word);
        assert_eq!(counter.final_output, segs(&["a", "b", "a"]));

        // Simultaneous single-step: p,b->b,v => /aba/ (never feeds itself in one step)
        let sim = simultaneous.apply(&word);
        assert_eq!(sim.output, segs(&["a", "b", "a"]));
    }

    #[test]
    fn step10_longest_match_first_is_independent_of_declaration_order() {
        let short_first = parse("sf", "t, t s -> d, d z / * _ *");
        let long_first = parse("lf", "t s, t -> d z, d / * _ *");
        let word = segs(&["t", "s", "a"]);

        let r1 = short_first.apply(&word);
        let r2 = long_first.apply(&word);
        assert_eq!(r1.output, segs(&["d", "z", "a"]));
        assert_eq!(r2.output, segs(&["d", "z", "a"]));
    }

    #[test]
    fn step10_simultaneous_single_pass_scanning_for_duplication_and_epenthesis() {
        let dup = parse("dup", "a -> a a / * _ *");
        assert_eq!(dup.apply(&segs(&["a"])).output, segs(&["a", "a"]));

        let ep = parse("ep", "0 -> j / a _ a");
        assert_eq!(
            ep.apply(&segs(&["a", "a", "a"])).output,
            segs(&["a", "j", "a", "j", "a"])
        );
    }

    #[test]
    fn step10_rejects_ambiguous_or_malformed_parallel_rules() {
        let check_err = |src: &str, expected_detail: &str| {
            let err = SoundChangeRule::parse_minimal(
                RuleId::new("rul_bad").unwrap(),
                EventId::new("evt_bad").unwrap(),
                src,
                &vowels(),
            )
            .expect_err("rule must be rejected");
            assert_eq!(err.code, DiagnosticCode::InvalidInput);
            assert_eq!(
                err.params.get("detail").map(String::as_str),
                Some(expected_detail),
                "unexpected detail for `{src}`: {:?}",
                err.params
            );
        };

        check_err("p,p -> b,d / * _ *", "duplicate_parallel_target");
        check_err("0,p -> j,b / a _ i", "mixed_epenthesis_in_parallel_rule");
        check_err("p,0 -> b,j / a _ i", "mixed_epenthesis_in_parallel_rule");
        check_err("0 -> j,w / a _ i", "mixed_epenthesis_in_parallel_rule");
        check_err("p,t,k -> b,d / V _ V", "parallel_class_length_mismatch");
        check_err("0 -> 0 / * _ *", "empty_target_and_replacement");
        check_err("p -> b / * _ i,", "empty_context_class_member");
    }

    #[test]
    fn step10_chain_budget_blocks_exponential_duplication_honestly() {
        let dup = parse("dup", "a -> a a / * _ *");
        let rules: Vec<SoundChangeRule> = (0..12).map(|_| dup.clone()).collect();
        let deriv = apply_diachronic_chain(&rules, &segs(&["a"]));
        assert!(deriv.truncated_by_budget);
        assert!(deriv.final_output.len() <= MAX_OUTPUT_SEGMENTS);
        assert_eq!(deriv.final_output.len(), 256);
    }
}
