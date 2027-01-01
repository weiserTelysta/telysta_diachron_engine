//! Scratch-only conditioned changes. The primary and joint outcomes replace
//! the very same matched span. Neither is a second scan of the primary output.
use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::id::{EventId, RuleId};
use crate::rng::{RngPath, RngTree};
use crate::sound_change::{SoundChangeRule, MAX_OUTPUT_SEGMENTS};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

const VERSION: &str = "linked-v1";
const MAX_SEGMENT_BYTES: usize = 64;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// One historical decision for every eligible site in this round.
    Event,
    /// Independent per original sample form and position in the round input.
    Site,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Trial {
    pub seed: u32,
    pub scope: Scope,
    pub words: Vec<String>,
    pub vowels: Vec<String>,
    pub steps: Vec<TrialStep>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TrialStep {
    /// Stable within a trial. Never substitute its position in the list.
    pub key: u32,
    pub rule: String,
    pub chance: u8,
    pub companion: Option<Companion>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Companion {
    /// Joint replacement when both draws pass, including any adjacent material.
    pub output: String,
    pub chance: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Skipped,
    Primary,
    Linked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    pub offset: usize,
    pub primary_roll: u8,
    pub companion_roll: Option<u8>,
    pub outcome: Outcome,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Round {
    pub key: u32,
    pub output: String,
    pub hits: Vec<Hit>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Trace {
    pub input: String,
    pub steps: Vec<Round>,
}

fn invalid(detail: &str) -> Diagnostic {
    Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", detail)
}

fn check_segments(parts: &[String]) -> Result<(), Diagnostic> {
    if parts.len() > MAX_OUTPUT_SEGMENTS || parts.iter().any(|s| s.len() > MAX_SEGMENT_BYTES) {
        return Err(invalid("linked_limits"));
    }
    Ok(())
}

struct Compiled {
    key: u32,
    rule: SoundChangeRule,
    chance: u8,
    joint: Option<(Vec<String>, u8)>,
    event: Option<Hit>,
}

impl Compiled {
    fn parse(step: &TrialStep, vowels: &BTreeSet<String>) -> Result<Self, Diagnostic> {
        if step.chance > 100 || step.companion.as_ref().is_some_and(|c| c.chance > 100) {
            return Err(invalid("linked_probability"));
        }
        let parse = |src: &str| {
            if src.len() > 2048 {
                return Err(invalid("linked_limits"));
            }
            let rule = SoundChangeRule::parse_minimal(
                RuleId::new(format!("rul_sample_{}", step.key))
                    .map_err(|_| invalid("linked_key"))?,
                EventId::new(format!("evt_sample_{}", step.key))
                    .map_err(|_| invalid("linked_key"))?,
                src,
                vowels,
            )?;
            if rule.target.is_empty() || !rule.parallel_mappings.is_empty() {
                return Err(invalid("linked_single_target"));
            }
            check_segments(&rule.target)?;
            check_segments(&rule.replacement)?;
            Ok(rule)
        };
        let rule = parse(&step.rule)?;
        if rule.target == rule.replacement {
            return Err(invalid("linked_no_change"));
        }
        let joint = if let Some(other) = &step.companion {
            // Parse as an RHS using the same DSL validator. Never interpret it as a
            // second rule, which might also affect old instances of the intermediate.
            if other.output.len() > 1024 {
                return Err(invalid("linked_limits"));
            }
            let replacement = parse(&format!("x -> {} / * _ *", other.output))?.replacement;
            if replacement == rule.replacement {
                return Err(invalid("linked_no_change"));
            }
            Some((replacement, other.chance))
        } else {
            None
        };
        Ok(Self {
            key: step.key,
            rule,
            chance: step.chance,
            joint,
            event: None,
        })
    }

    fn decide(
        &mut self,
        tree: RngTree,
        scope: Scope,
        form: &str,
        offset: usize,
    ) -> Result<Hit, Diagnostic> {
        if let Some(shared) = self.event {
            return Ok(Hit { offset, ..shared });
        }
        let prefix = match scope {
            Scope::Event => format!("{VERSION}.e{}.event", self.key),
            Scope::Site => format!("{VERSION}.e{}.site.{form}.p{offset}", self.key),
        };
        let roll = |channel: &str| -> Result<u8, Diagnostic> {
            let path =
                RngPath::parse(format!("{prefix}.{channel}")).map_err(|_| invalid("linked_key"))?;
            let mut stream = tree
                .budgeted_stream(&path, 8)
                .map_err(|_| invalid("linked_limits"))?;
            let value = stream.uniform(100).map_err(|_| invalid("linked_limits"))?;
            Ok(value as u8 + 1)
        };
        let primary_roll = roll("primary")?;
        let mut companion_roll = None;
        let outcome = if primary_roll > self.chance {
            Outcome::Skipped
        } else if let Some((_, chance)) = &self.joint {
            let value = roll("companion")?;
            companion_roll = Some(value);
            if value <= *chance {
                Outcome::Linked
            } else {
                Outcome::Primary
            }
        } else {
            Outcome::Primary
        };
        let hit = Hit {
            offset,
            primary_roll,
            companion_roll,
            outcome,
        };
        if scope == Scope::Event {
            self.event = Some(hit);
        }
        Ok(hit)
    }

    fn apply(
        &mut self,
        tree: RngTree,
        scope: Scope,
        form: &str,
        input: &[String],
    ) -> Result<(Vec<String>, Vec<Hit>), Diagnostic> {
        let mut output = Vec::with_capacity(input.len());
        let mut hits = Vec::new();
        let mut start = 0;
        // One left-to-right scan of the pre-event form, including skipped spans.
        // Reserve the entire target even if the primary draw misses.
        while start < input.len() {
            let end = start + self.rule.target.len();
            let matched = input[start..].starts_with(&self.rule.target)
                && self.rule.left.matches_left(input, start)
                && self.rule.right.matches_right(input, end);
            let chunk = if matched {
                let hit = self.decide(tree, scope, form, start)?;
                hits.push(hit);
                let original = &input[start..end];
                start = end;
                match hit.outcome {
                    Outcome::Skipped => original,
                    Outcome::Primary => &self.rule.replacement,
                    Outcome::Linked => self
                        .joint
                        .as_ref()
                        .ok_or_else(|| invalid("linked_no_change"))?
                        .0
                        .as_slice(),
                }
            } else {
                start += 1;
                &input[start - 1..start]
            };
            if chunk.len() > MAX_OUTPUT_SEGMENTS - output.len() {
                return Err(invalid("execution_budget_exceeded")
                    .with_param("maxSegments", MAX_OUTPUT_SEGMENTS.to_string()));
            }
            output.extend_from_slice(chunk);
        }
        Ok((output, hits))
    }
}

/// Read-only trial over explicitly segmented IPA. A failed step invalidates the
/// entire trace. This function has no handle to a project or a candidate receipt.
pub fn preview(trial: &Trial) -> Result<Vec<Trace>, Diagnostic> {
    if !(1..=32).contains(&trial.words.len())
        || !(1..=8).contains(&trial.steps.len())
        || trial.vowels.len() > 128
        || trial
            .vowels
            .iter()
            .any(|v| v.is_empty() || v.len() > MAX_SEGMENT_BYTES || v.contains(char::is_whitespace))
    {
        return Err(invalid("linked_limits"));
    }
    let vowels = trial.vowels.iter().cloned().collect();
    let mut ids = BTreeSet::new();
    let mut steps = Vec::new();
    for step in &trial.steps {
        if !ids.insert(step.key) {
            return Err(invalid("linked_key"));
        }
        steps.push(
            Compiled::parse(step, &vowels)
                .map_err(|e| e.with_param("step", step.key.to_string()))?,
        );
    }
    let tree = RngTree::new(u64::from(trial.seed));
    let mut traces = Vec::with_capacity(trial.words.len());
    for word in &trial.words {
        if word.len() > 4096 || word.trim().is_empty() {
            return Err(invalid("linked_limits"));
        }
        let mut segments: Vec<_> = word.split_whitespace().map(String::from).collect();
        check_segments(&segments)?;
        let input = segments.join(" ");
        let form = format!("{:x}", Sha256::digest(input.as_bytes()));
        let mut trace = Trace {
            input,
            steps: Vec::with_capacity(steps.len()),
        };
        for step in &mut steps {
            let (output, hits) = step
                .apply(tree, trial.scope, &form, &segments)
                .map_err(|e| e.with_param("step", step.key.to_string()))?;
            trace.steps.push(Round {
                key: step.key,
                output: output.join(" "),
                hits,
            });
            segments = output;
        }
        traces.push(trace);
    }
    Ok(traces)
}
