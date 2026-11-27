//! Snapshots captured with the matching pre-change Rust 1.88 CLI binaries.
//! Expected manifest/request/object hashes are frozen input, never regenerated
//! by the implementation under test. Linux is the supported finite write host.
#![cfg(target_os = "linux")]
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use telysta_core::finite::{FiniteProject, FiniteRequest};
use telysta_storage::finite::FiniteProjectStore;

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn pre_canon_v1_v2_manifest_requests_and_five_documents_keep_their_exact_bytes() {
    assert_byte_baseline(
        include_str!("../../telysta-core/tests/fixtures/finite_pre_canon_bytes_v1.json"),
        "telysta-pre-canon-byte-baseline.v1",
        7,
        2,
    );
}

#[test]
fn pre_sound_v1_v3_canon_and_branch_states_keep_their_exact_bytes() {
    // Captured from the real post-canon/pre-sound Rust1.88 CLI and archived
    // source subject, before changing any production sound/root implementation.
    assert_byte_baseline(
        include_str!("../../telysta-core/tests/fixtures/finite_pre_sound_bytes_v1.json"),
        "telysta-pre-sound-byte-baseline.v1",
        10,
        2,
    );
}

#[test]
fn pre_lexicon_v4_configured_canon_and_branches_keep_their_exact_bytes() {
    // Real configured v4 CLI states, captured before any lexical v5 writer.
    assert_byte_baseline(
        include_str!("../../telysta-core/tests/fixtures/finite_pre_lexicon_bytes_v1.json"),
        "telysta-pre-lexicon-byte-baseline.v1",
        10,
        2,
    );
}

#[test]
fn pre_reference_v5_polysemy_sources_canon_and_old_branch_retries_keep_exact_bytes() {
    assert_byte_baseline(
        include_str!("../../telysta-core/tests/fixtures/finite_pre_reference_bytes_v1.json"),
        "telysta-pre-reference-byte-baseline.v1",
        18,
        4,
    );
}

fn assert_byte_baseline(raw: &str, schema: &str, steps_per_case: usize, cases_expected: usize) {
    let baseline: Value = serde_json::from_str(raw).unwrap();
    assert_eq!(baseline["schemaVersion"], schema);
    let cases = baseline["cases"].as_array().unwrap();
    assert_eq!(cases.len(), cases_expected);
    for (index, case) in cases.iter().enumerate() {
        let dir = Temp(std::env::temp_dir().join(format!(
                "telysta-byte-baseline-{schema}-{}-{}-{index}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            )));
        let store = FiniteProjectStore::new(&dir.0).unwrap();
        let steps = case["steps"].as_array().unwrap();
        assert_eq!(steps.len(), steps_per_case);
        let mut memory: Option<FiniteProject> = None;
        for step in steps {
            let request: FiniteRequest = serde_json::from_value(step["request"].clone()).unwrap();
            assert_eq!(
                request.request_hash().unwrap().as_str(),
                step["requestHash"].as_str().unwrap()
            );
            let saved = store.submit(request).unwrap();
            if let Some(expected) = step.get("originalResult") {
                assert_eq!(
                    serde_json::to_value(&saved.original_result).unwrap(),
                    *expected
                );
                assert_eq!(saved.replayed, step["replayed"].as_bool().unwrap());
            }
            let project = &saved.loaded.project;
            if let Some(prior) = &memory {
                project.verify_extension_of(prior).unwrap();
            }
            assert_eq!(
                project.head().as_str(),
                step["historyHead"].as_str().unwrap()
            );
            assert_eq!(
                project.state_hash().as_str(),
                step["stateSemanticHash"].as_str().unwrap()
            );
            assert_eq!(
                project.root_spec().profile(),
                case["profile"].as_str().unwrap()
            );
            assert_eq!(
                project.root_spec().seed().to_string(),
                case["seed"].as_str().unwrap()
            );
            assert_eq!(
                saved.loaded.authority.as_str(),
                step["authorityHash"].as_str().unwrap()
            );
            let bytes = fs::read(dir.0.join("project.json")).unwrap();
            assert_eq!(
                format!("{:x}", Sha256::digest(&bytes)),
                step["manifestSha256"].as_str().unwrap()
            );
            let objects = project.objects();
            if let Some(expected) = step.get("sourceHashes") {
                let actual: Vec<_> = project
                    .samples()
                    .iter()
                    .map(|source| {
                        serde_json::json!({
                            "id":source.id,"hash":telysta_core::finite::canon_source_hash(source)
                        })
                    })
                    .collect();
                assert_eq!(serde_json::to_value(actual).unwrap(), *expected);
            }
            for (name, object) in [
                ("history", &objects.history),
                ("proof", &objects.proof),
                ("dependencies", &objects.dependencies),
                ("ledger", &objects.ledger),
                ("samples", &objects.samples),
            ] {
                assert_eq!(
                    object.hash().as_str(),
                    step["objectHashes"][name].as_str().unwrap()
                );
                assert_eq!(
                    fs::read(dir.0.join("objects").join(object.hash().as_str())).unwrap(),
                    object.bytes()
                );
            }
            assert_eq!(store.load().unwrap().project.objects(), objects);
            assert_eq!(fs::read(dir.0.join("project.json")).unwrap(), bytes);
            memory = Some(project.clone());
        }
    }
}
