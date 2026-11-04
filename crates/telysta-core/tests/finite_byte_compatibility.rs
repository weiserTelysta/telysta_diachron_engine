//! Frozen accepted finite-project output from before branch implementation.
//! Requests and byte hashes were captured with the repository lockfile; this
//! test must never regenerate its own expected data from the current writer.
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;
use telysta_core::{
    finite::{FiniteProject, FiniteRequest, FiniteTransaction},
    preview::ProfileId,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Baseline {
    schema_version: String,
    cases: Vec<Case>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    profile: ProfileId,
    seed: String,
    steps: Vec<Step>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Step {
    request: Value,
    request_hash: String,
    history_head: String,
    state_semantic_hash: String,
    object_hashes: ObjectHashes,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ObjectHashes {
    history: String,
    proof: String,
    dependencies: String,
    ledger: String,
    samples: String,
}

#[test]
fn frozen_v1_formal_objects_and_requests_survive_branch_development() {
    let baseline: Baseline =
        serde_json::from_str(include_str!("fixtures/finite_pre_branch_bytes_v1.json")).unwrap();
    assert_eq!(
        baseline.schema_version,
        "telysta-pre-branch-byte-baseline.v1"
    );
    assert_eq!(baseline.cases.len(), 6);
    let mut cases_seen = BTreeSet::new();
    for case in baseline.cases {
        assert!(cases_seen.insert((case.profile.as_str().to_owned(), case.seed.clone())));
        assert_eq!(case.steps.len(), 4);
        let mut prior: Option<FiniteProject> = None;
        for step in case.steps {
            let request: FiniteRequest = serde_json::from_value(step.request).unwrap();
            assert_eq!(request.request_hash().unwrap().as_str(), step.request_hash);
            let project = match prior.as_ref() {
                Some(prior) => FiniteTransaction::apply(prior, request),
                None => FiniteTransaction::create(request),
            }
            .unwrap()
            .into_project();
            assert_eq!(project.root_spec().profile_id().unwrap(), case.profile);
            assert_eq!(project.root_spec().seed().to_string(), case.seed);
            assert_eq!(project.head().as_str(), step.history_head);
            assert_eq!(project.state_hash().as_str(), step.state_semantic_hash);
            let objects = project.objects();
            for (object, expected) in [
                (&objects.history, &step.object_hashes.history),
                (&objects.proof, &step.object_hashes.proof),
                (&objects.dependencies, &step.object_hashes.dependencies),
                (&objects.ledger, &step.object_hashes.ledger),
                (&objects.samples, &step.object_hashes.samples),
            ] {
                assert_eq!(
                    object.hash().as_str(),
                    expected,
                    "{}",
                    case.profile.as_str()
                );
            }
            assert_eq!(
                FiniteProject::load_objects(&objects).unwrap().objects(),
                objects
            );
            prior = Some(project);
        }
    }
    let expected: BTreeSet<_> = [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1]
        .into_iter()
        .flat_map(|profile| {
            [0_u64, 42, u64::MAX].map(|seed| (profile.as_str().to_owned(), seed.to_string()))
        })
        .collect();
    assert_eq!(cases_seen, expected);
}
