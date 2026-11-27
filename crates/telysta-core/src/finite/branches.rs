//! Named branches share validated linguistic ancestry; labels never replace IDs.
use super::model::{
    domain, invalid, required_option, text, BranchStateHash, FiniteError, HistoryHead,
};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const MAX_BRANCHES: usize = 32;
pub(super) type Parents = BTreeMap<HistoryHead, Option<HistoryHead>>;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct BranchId(String);
impl BranchId {
    pub fn parse(raw: impl Into<String>) -> Result<Self, FiniteError> {
        let raw = raw.into();
        if raw.is_empty()
            || raw.len() > 64
            || !raw
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
            || !raw.as_bytes()[0].is_ascii_alphanumeric()
        {
            return Err(invalid("branch id must be bounded lowercase ASCII"));
        }
        Ok(Self(raw))
    }
    pub fn main() -> Self {
        Self("main".into())
    }
}
impl<'de> Deserialize<'de> for BranchId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::parse(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BranchRecord {
    id: BranchId,
    label: String,
    #[serde(deserialize_with = "required_option")]
    source_branch: Option<BranchId>,
    fork_head: HistoryHead,
    head: HistoryHead,
}

impl BranchRecord {
    pub fn id(&self) -> &BranchId {
        &self.id
    }
    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn source_branch(&self) -> Option<&BranchId> {
        self.source_branch.as_ref()
    }
    pub fn fork_head(&self) -> &HistoryHead {
        &self.fork_head
    }
    pub fn head(&self) -> &HistoryHead {
        &self.head
    }
}
impl BranchId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct BranchState {
    schema_version: String,
    active_branch: BranchId,
    branches: Vec<BranchRecord>,
}
impl BranchState {
    pub(super) fn initial(root_head: &HistoryHead) -> Self {
        Self {
            schema_version: "telysta-finite-branches.v1".into(),
            active_branch: BranchId::main(),
            branches: vec![BranchRecord {
                id: BranchId::main(),
                label: "主支".into(),
                source_branch: None,
                fork_head: root_head.clone(),
                head: root_head.clone(),
            }],
        }
    }
    pub(super) fn linear(root: &HistoryHead, tip: &HistoryHead) -> Self {
        let mut value = Self::initial(root);
        value.branches[0].head = tip.clone();
        value
    }
    pub(super) fn records(&self) -> &[BranchRecord] {
        &self.branches
    }
    pub(super) fn get(&self, id: &BranchId) -> Result<&BranchRecord, FiniteError> {
        self.branches
            .iter()
            .find(|branch| &branch.id == id)
            .ok_or_else(|| invalid("unknown branch id"))
    }
    pub(super) fn active(&self) -> Result<&BranchRecord, FiniteError> {
        self.get(&self.active_branch)
    }
    pub(super) fn fork(
        &self,
        id: BranchId,
        label: String,
        source_branch: &BranchId,
        source_head: &HistoryHead,
        parents: &Parents,
    ) -> Result<Self, FiniteError> {
        text(&label, "branch display name", 160)?;
        if self.branches.len() >= MAX_BRANCHES || id == BranchId::main() || self.get(&id).is_ok() {
            return Err(invalid("branch id reused or branch limit reached"));
        }
        let source = self.get(source_branch)?;
        let path = ancestry(&source.head, parents)?;
        let source_position = path.iter().position(|head| head == source_head);
        let fork_position = path.iter().position(|head| head == &source.fork_head);
        if !matches!((source_position, fork_position), (Some(source), Some(fork)) if source <= fork)
        {
            return Err(invalid("fork head is not on source branch ancestry"));
        }
        let mut next = self.clone();
        next.branches.push(BranchRecord {
            id: id.clone(),
            label,
            source_branch: Some(source_branch.clone()),
            fork_head: source_head.clone(),
            head: source_head.clone(),
        });
        next.active_branch = id;
        Ok(next)
    }
    pub(super) fn select(&self, id: &BranchId) -> Result<Self, FiniteError> {
        self.get(id)?;
        if id == &self.active_branch {
            return Err(invalid("branch is already selected"));
        }
        let mut next = self.clone();
        next.active_branch = id.clone();
        Ok(next)
    }
    pub(super) fn advanced(
        &self,
        new_head: &HistoryHead,
        parent_head: &HistoryHead,
        parents_before: &Parents,
    ) -> Result<Self, FiniteError> {
        if parents_before.contains_key(new_head) || parent_head != &self.active()?.head {
            return Err(invalid("branch advance must extend its own head"));
        }
        ancestry(parent_head, parents_before)?;
        let mut next = self.clone();
        let active = next
            .branches
            .iter_mut()
            .find(|branch| branch.id == self.active_branch)
            .expect("constructed active branch");
        active.head = new_head.clone();
        Ok(next)
    }
    pub(super) fn fingerprint(&self) -> BranchStateHash {
        BranchStateHash::parse(domain("telysta-finite-branches.v1", self))
            .expect("SHA256 branch digest")
    }
}

/// Nearest node first. Even candidate input must terminate at an existing root;
/// an unknown parent or cycle is an error, never a guessed common ancestor.
pub(super) fn ancestry(
    head: &HistoryHead,
    parents: &Parents,
) -> Result<Vec<HistoryHead>, FiniteError> {
    let mut path = Vec::new();
    let mut seen = BTreeSet::new();
    let mut cursor = Some(head);
    while let Some(head) = cursor {
        if !seen.insert(head.clone()) {
            return Err(invalid("cyclic branch ancestry"));
        }
        path.push(head.clone());
        cursor = parents
            .get(head)
            .ok_or_else(|| invalid("unknown branch ancestry node"))?
            .as_ref();
    }
    Ok(path)
}
pub(super) fn common_ancestor(
    a: &HistoryHead,
    b: &HistoryHead,
    parents: &Parents,
) -> Result<Option<HistoryHead>, FiniteError> {
    let a: BTreeSet<_> = ancestry(a, parents)?.into_iter().collect();
    Ok(ancestry(b, parents)?
        .into_iter()
        .find(|head| a.contains(head)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn head(n: u64) -> HistoryHead {
        HistoryHead::parse(format!("{n:064x}")).unwrap()
    }
    fn parents() -> Parents {
        [(head(0), None), (head(1), Some(head(0)))]
            .into_iter()
            .collect()
    }
    fn main_state() -> BranchState {
        BranchState::initial(&head(0))
            .advanced(&head(1), &head(0), &[(head(0), None)].into_iter().collect())
            .unwrap()
    }
    pub(super) fn fork(state: &BranchState) -> BranchState {
        state
            .fork(
                BranchId::parse("north").unwrap(),
                "北方支系".into(),
                &BranchId::main(),
                &head(0),
                &parents(),
            )
            .unwrap()
    }
    #[test]
    fn fork_from_an_old_node_preserves_the_source_and_does_not_invent_a_revision() {
        let source = main_state();
        let before = source.fingerprint();
        let next = fork(&source);
        assert_eq!(source.fingerprint(), before);
        assert_eq!(next.active().unwrap().fork_head, head(0));
        assert_eq!(next.active().unwrap().head, head(0));
        assert_eq!(next.active().unwrap().source_branch, Some(BranchId::main()));
        assert_eq!(next.get(&BranchId::main()).unwrap().head, head(1));
        assert_eq!(parents().len(), 2);
        assert_ne!(next.fingerprint(), before);
    }
    #[test]
    fn advancing_and_selecting_touch_only_the_intended_branch() {
        let source = fork(&main_state());
        let mut graph = parents();
        graph.insert(head(2), Some(head(0)));
        let changed = source.advanced(&head(2), &head(0), &parents()).unwrap();
        assert_eq!(changed.active().unwrap().head, head(2));
        assert_eq!(changed.get(&BranchId::main()).unwrap().head, head(1));
        assert_eq!(changed.active().unwrap().fork_head, head(0));
        let selected = changed.select(&BranchId::main()).unwrap();
        assert_eq!(selected.active().unwrap().head, head(1));
        assert_eq!(selected.branches, changed.branches);
        assert_ne!(selected.fingerprint(), changed.fingerprint());
        assert_eq!(
            common_ancestor(&head(1), &head(2), &graph).unwrap(),
            Some(head(0))
        );
        assert_eq!(
            common_ancestor(&head(2), &head(2), &graph).unwrap(),
            Some(head(2))
        );
    }
    #[test]
    fn invalid_forks_and_cross_branch_advances_leave_the_original_untouched() {
        let source = fork(&main_state());
        let before = source.fingerprint();
        assert!(source.advanced(&head(1), &head(0), &parents()).is_err());
        // Once north has its own successor, the main successor is not an advance.
        let mut graph = parents();
        graph.insert(head(2), Some(head(0)));
        let changed = source.advanced(&head(2), &head(0), &parents()).unwrap();
        assert!(changed.advanced(&head(1), &head(0), &graph).is_err());
        assert!(changed.advanced(&head(3), &head(1), &graph).is_err());
        for (id, label, branch, h) in [
            ("main", "main", "main", head(0)),
            ("north", "duplicate", "main", head(0)),
            ("new", "", "main", head(0)),
            ("new", "new", "missing", head(0)),
            ("new", "new", "north", head(1)),
            ("new", "new", "main", head(9)),
        ] {
            assert!(source
                .fork(
                    BranchId::parse(id).unwrap(),
                    label.into(),
                    &BranchId::parse(branch).unwrap(),
                    &h,
                    &parents()
                )
                .is_err());
        }
        assert!(source.select(&source.active_branch).is_err());
        assert!(source.select(&BranchId::parse("missing").unwrap()).is_err());
        assert_eq!(source.fingerprint(), before);
    }
    #[test]
    fn branch_id_wire_shape_source_null_and_limits_are_closed() {
        for bad in ["", "../north", "北方", "-north", "North", "with space"] {
            assert!(BranchId::parse(bad).is_err());
        }
        assert!(BranchId::parse("a".repeat(65)).is_err());
        let initial = BranchState::initial(&head(0));
        let mut value = serde_json::to_value(&initial).unwrap();
        assert!(value["branches"][0]["sourceBranch"].is_null());
        value["branches"][0]
            .as_object_mut()
            .unwrap()
            .remove("sourceBranch");
        assert!(serde_json::from_value::<BranchState>(value).is_err());
        let mut state = main_state();
        for n in 1..MAX_BRANCHES {
            state = state
                .fork(
                    BranchId::parse(format!("b{n}")).unwrap(),
                    format!("branch {n}"),
                    &BranchId::main(),
                    &head(0),
                    &parents(),
                )
                .unwrap();
        }
        assert!(state
            .fork(
                BranchId::parse("overflow").unwrap(),
                "overflow".into(),
                &BranchId::main(),
                &head(0),
                &parents()
            )
            .is_err());
    }
    #[test]
    fn broken_or_cyclic_parent_chains_are_rejected_instead_of_guessed() {
        let mut graph = parents();
        graph.insert(head(0), Some(head(1)));
        assert!(common_ancestor(&head(0), &head(1), &graph).is_err());
        graph.insert(head(0), Some(head(9)));
        assert!(ancestry(&head(1), &graph).is_err());
        assert!(ancestry(&head(9), &parents()).is_err());
        let mut malformed = BranchState::initial(&head(0));
        malformed.active_branch = BranchId::parse("missing").unwrap();
        assert!(malformed.active().is_err());
        assert!(malformed.advanced(&head(1), &head(0), &parents()).is_err());
    }

    #[test]
    fn a_branch_cannot_claim_to_own_a_stage_before_its_own_fork() {
        let source = main_state();
        let north_id = BranchId::parse("north").unwrap();
        let north = source
            .fork(
                north_id.clone(),
                "north".into(),
                &BranchId::main(),
                &head(1),
                &parents(),
            )
            .unwrap();
        assert!(north
            .fork(
                BranchId::parse("older").unwrap(),
                "older".into(),
                &north_id,
                &head(0),
                &parents()
            )
            .is_err());
        assert!(north
            .fork(
                BranchId::parse("peer").unwrap(),
                "peer".into(),
                &north_id,
                &head(1),
                &parents()
            )
            .is_ok());
        assert_eq!(
            common_ancestor(&head(0), &head(1), &parents()).unwrap(),
            Some(head(0))
        );
    }

    #[test]
    fn linguistic_continuation_uses_the_saved_source_not_the_last_created_state() {
        use crate::{
            execution_identity::{OperationId, ProjectId, RunId},
            finite::{
                FiniteAuthorityHash, FiniteCommand, FiniteProject, FiniteRequest,
                FiniteTransaction, LanguageAction, LanguageId, RootSpec,
            },
            preview::{
                history::{BuiltinChange, SpellingMode},
                Lexeme, Noun, ProfileId,
            },
        };
        fn request(
            key: &str,
            prior: Option<&FiniteProject>,
            action: LanguageAction,
        ) -> FiniteRequest {
            FiniteRequest::new(
                ProjectId::new("branch-source-probe").unwrap(),
                LanguageId::new("branch-source-probe").unwrap(),
                key,
                OperationId::new(key).unwrap(),
                RunId::new(key).unwrap(),
                prior.map(|_| FiniteAuthorityHash::parse("a".repeat(64)).unwrap()),
                prior.map(|p| p.head().clone()),
                "explicit branch source probe",
                FiniteCommand::Language {
                    action,
                    sample_changes: vec![],
                },
            )
            .unwrap()
        }
        for (profile, noun) in [
            (ProfileId::AgglutinativeV1, Noun::Child),
            (ProfileId::IsolatingSvoV1, Noun::Bird),
        ] {
            let root = FiniteTransaction::create(request(
                "root",
                None,
                LanguageAction::CreateRoot {
                    spec: RootSpec::for_profile(
                        profile,
                        42,
                        "source origin",
                        SpellingMode::Phonemic,
                    )
                    .unwrap(),
                },
            ))
            .unwrap()
            .into_project();
            let main = FiniteTransaction::apply(
                &root,
                request(
                    "main-voice",
                    Some(&root),
                    LanguageAction::AppendSoundChanges {
                        changes: vec![BuiltinChange::IntervocalicVoicing],
                    },
                ),
            )
            .unwrap()
            .into_project();
            let reopened = FiniteProject::load_objects(&main.objects()).unwrap();
            let source = reopened.bootstrap_language_at(root.head()).unwrap();
            let branch = source
                .evolve(
                    &[BuiltinChange::FinalFrontVowelLoss.rule()],
                    source.spelling_mode(),
                )
                .unwrap();
            let incorrect_last = reopened
                .bootstrap_language()
                .evolve(
                    &[BuiltinChange::FinalFrontVowelLoss.rule()],
                    source.spelling_mode(),
                )
                .unwrap();
            assert_ne!(
                branch.pronunciation(Lexeme::Noun(noun)),
                incorrect_last.pronunciation(Lexeme::Noun(noun))
            );
            assert_eq!(branch.rules().len(), 1);
            assert_eq!(reopened.bootstrap_language().rules().len(), 1);
            assert_eq!(source.rules().len(), 0);
            assert_eq!(branch.profile(), profile);
            assert_eq!(reopened.objects(), main.objects());
        }
    }
}
