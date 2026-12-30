//! Historical timelines (`Lect`, `HistoricalStage`, `HistoricalEvent`),
//! stage-relative `FormationAnchor`s, and cross-branch partial-order cycle guard (`A01`, `C20`, `C33`).

use crate::diagnostic::{Diagnostic, DiagnosticCode};
use crate::id::{EventId, LectId, StageId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// A historical variety / branch (distinct from both ProjectRevision and DesignVariant).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lect {
    pub id: LectId,
    pub name: String,
    pub parent_lect: Option<LectId>,
    /// Ordered sequence of historical stages from earliest to latest.
    pub stage_order: Vec<StageId>,
}

/// An event occurring within a historical stage (e.g., a sound-change rule application).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoricalEvent {
    pub id: EventId,
    pub stage_id: StageId,
    pub label: String,
}

/// A historical stage inside a lect with an ordered event sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoricalStage {
    pub id: StageId,
    pub lect_id: LectId,
    pub label: String,
    pub event_order: Vec<EventId>,
}

/// Anchor determining where an entry/borrowing enters a historical stage (`A01`).
/// Evaluation ALWAYS uses this historical anchor rather than UI entry/insertion order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "eventId", rename_all = "snake_case")]
pub enum FormationAnchor {
    StageStart,
    Before(EventId),
    After(EventId),
    StageEnd,
}

/// Resolution result for a `FormationAnchor` against a `HistoricalStage`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum AnchorResolution {
    /// Entry participates starting at `first_event_index` (0..=event_order.len()).
    Valid { first_event_index: usize },
    /// The referenced event was moved out of this stage or deleted (`C20`).
    NeedsReanchor {
        missing_event: EventId,
        diagnostic: Diagnostic,
    },
}

impl HistoricalStage {
    pub fn new(id: StageId, lect_id: LectId, label: impl Into<String>) -> Self {
        Self {
            id,
            lect_id,
            label: label.into(),
            event_order: Vec::new(),
        }
    }

    pub fn push_event(&mut self, event_id: EventId) {
        if !self.event_order.contains(&event_id) {
            self.event_order.push(event_id);
        }
    }

    pub fn remove_event(&mut self, event_id: &EventId) -> bool {
        let before = self.event_order.len();
        self.event_order.retain(|id| id != event_id);
        self.event_order.len() != before
    }

    /// Resolve an anchor into the index of the first event in `self.event_order`
    /// that applies to an entry with this anchor.
    pub fn resolve_anchor(&self, anchor: &FormationAnchor) -> AnchorResolution {
        match anchor {
            FormationAnchor::StageStart => AnchorResolution::Valid {
                first_event_index: 0,
            },
            FormationAnchor::StageEnd => AnchorResolution::Valid {
                first_event_index: self.event_order.len(),
            },
            FormationAnchor::Before(evt) => match self.event_order.iter().position(|e| e == evt) {
                Some(idx) => AnchorResolution::Valid {
                    first_event_index: idx,
                },
                None => AnchorResolution::NeedsReanchor {
                    missing_event: evt.clone(),
                    diagnostic: Diagnostic::error(DiagnosticCode::AnchorNeedsReanchor)
                        .with_param("eventId", evt.as_str())
                        .with_param("stageId", self.id.as_str()),
                },
            },
            FormationAnchor::After(evt) => match self.event_order.iter().position(|e| e == evt) {
                Some(idx) => AnchorResolution::Valid {
                    first_event_index: idx + 1,
                },
                None => AnchorResolution::NeedsReanchor {
                    missing_event: evt.clone(),
                    diagnostic: Diagnostic::error(DiagnosticCode::AnchorNeedsReanchor)
                        .with_param("eventId", evt.as_str())
                        .with_param("stageId", self.id.as_str()),
                },
            },
        }
    }

    /// Returns the ordered slice of events applicable to an entry at `anchor`.
    pub fn applicable_events<'a>(
        &'a self,
        anchor: &FormationAnchor,
    ) -> Result<&'a [EventId], Diagnostic> {
        match self.resolve_anchor(anchor) {
            AnchorResolution::Valid { first_event_index } => {
                Ok(&self.event_order[first_event_index..])
            }
            AnchorResolution::NeedsReanchor { diagnostic, .. } => Err(diagnostic),
        }
    }
}

/// Cross-branch temporal constraint between two historical stages (`C33`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemporalRelation {
    /// `lhs` strictly precedes `rhs` (`lhs < rhs`).
    StrictlyBefore,
    /// `lhs` is contemporaneous with `rhs` (`lhs == rhs`).
    Contemporaneous,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemporalConstraint {
    pub lhs: StageId,
    pub relation: TemporalRelation,
    pub rhs: StageId,
}

/// Partial-order timeline graph supporting both strict `<` edges and `==` equivalence classes.
/// Detects transitive cycles across lects (e.g. `North S2 == South S1`, `South S3 < East S2`,
/// `East S2 < North S1` with intra-lect order `North S1 < North S2`, `South S1 < South S3`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineConstraintGraph {
    nodes: BTreeSet<StageId>,
    constraints: Vec<TemporalConstraint>,
}

impl TimelineConstraintGraph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a lect's ordered stages, adding intra-lect `s[i] < s[i+1]` constraints.
    pub fn add_lect_chain(&mut self, stage_order: &[StageId]) -> Result<(), Diagnostic> {
        let mut trial = self.clone();
        for stage in stage_order {
            trial.nodes.insert(stage.clone());
        }
        for pair in stage_order.windows(2) {
            trial.constraints.push(TemporalConstraint {
                lhs: pair[0].clone(),
                relation: TemporalRelation::StrictlyBefore,
                rhs: pair[1].clone(),
            });
        }
        trial.validate()?;
        *self = trial;
        Ok(())
    }

    /// Attempt to add a temporal constraint; rejects atomically without mutating state if a cycle forms.
    pub fn add_constraint(
        &mut self,
        lhs: StageId,
        relation: TemporalRelation,
        rhs: StageId,
    ) -> Result<(), Diagnostic> {
        let mut trial = self.clone();
        trial.nodes.insert(lhs.clone());
        trial.nodes.insert(rhs.clone());
        trial
            .constraints
            .push(TemporalConstraint { lhs, relation, rhs });
        trial.validate()?;
        *self = trial;
        Ok(())
    }

    pub fn constraints(&self) -> &[TemporalConstraint] {
        &self.constraints
    }

    /// Validate that collapsing all `==` equivalence classes yields a strict DAG over `<` edges.
    pub fn validate(&self) -> Result<(), Diagnostic> {
        // 1. Build Union-Find over all nodes for Contemporaneous (`==`) constraints.
        let mut parent: BTreeMap<StageId, StageId> = self
            .nodes
            .iter()
            .map(|id| (id.clone(), id.clone()))
            .collect();

        fn find(parent: &mut BTreeMap<StageId, StageId>, x: &StageId) -> StageId {
            let p = parent.get(x).cloned().unwrap_or_else(|| x.clone());
            if &p == x {
                p
            } else {
                let root = find(parent, &p);
                parent.insert(x.clone(), root.clone());
                root
            }
        }

        for c in &self.constraints {
            if c.relation == TemporalRelation::Contemporaneous {
                let ra = find(&mut parent, &c.lhs);
                let rb = find(&mut parent, &c.rhs);
                if ra != rb {
                    // Canonical union by lexicographical order for determinism.
                    if ra < rb {
                        parent.insert(rb, ra);
                    } else {
                        parent.insert(ra, rb);
                    }
                }
            }
        }

        // 2. Collect quotient classes and strict `<` edges between classes.
        let mut classes: BTreeSet<StageId> = BTreeSet::new();
        for node in &self.nodes {
            classes.insert(find(&mut parent, node));
        }

        let mut adj: BTreeMap<StageId, BTreeSet<StageId>> = classes
            .iter()
            .map(|c| (c.clone(), BTreeSet::new()))
            .collect();
        let mut indegree: BTreeMap<StageId, usize> =
            classes.iter().map(|c| (c.clone(), 0)).collect();

        for c in &self.constraints {
            if c.relation == TemporalRelation::StrictlyBefore {
                let ra = find(&mut parent, &c.lhs);
                let rb = find(&mut parent, &c.rhs);
                if ra == rb {
                    return Err(Diagnostic::error(DiagnosticCode::TimelineCycleDetected)
                        .with_param("lhs", c.lhs.as_str())
                        .with_param("rhs", c.rhs.as_str()));
                }
                if adj.entry(ra).or_default().insert(rb.clone()) {
                    *indegree.entry(rb).or_insert(0) += 1;
                }
            }
        }

        // 3. Deterministic Kahn's topological sort over equivalence classes.
        let mut queue: VecDeque<StageId> = indegree
            .iter()
            .filter(|(_, &deg)| deg == 0)
            .map(|(k, _)| k.clone())
            .collect();
        let mut visited = 0usize;

        while let Some(u) = queue.pop_front() {
            visited += 1;
            if let Some(neighbors) = adj.get(&u) {
                for v in neighbors {
                    let deg = indegree.get_mut(v).expect("class exists");
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(v.clone());
                    }
                }
            }
        }

        if visited != classes.len() {
            return Err(Diagnostic::error(DiagnosticCode::TimelineCycleDetected));
        }
        Ok(())
    }
}
