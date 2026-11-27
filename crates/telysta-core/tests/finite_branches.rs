use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange as Change, SpellingMode},
        Lexeme, Noun, ProfileId,
    },
};

fn root(profile: ProfileId) -> (FiniteProject, FiniteRequest) {
    let req = FiniteRequest::new(
        ProjectId::new("branch-test").unwrap(),
        LanguageId::new("branch-test").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "ancestral origin",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot {
                spec: RootSpec::for_profile(profile, 42, "creative root", SpellingMode::Phonemic)
                    .unwrap(),
            },
            sample_changes: vec![SampleChange::Add {
                id: "name".into(),
                input: SampleInput::SurfaceText {
                    text: "telysta".into(),
                },
                annotation: "meaning and pronunciation unresolved".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    )
    .unwrap();
    (
        FiniteTransaction::create(req.clone())
            .unwrap()
            .into_project(),
        req,
    )
}
fn request(p: &FiniteProject, key: &str, command: FiniteCommand) -> FiniteRequest {
    FiniteRequest::branch_request(
        p,
        FiniteAuthorityHash::parse("a".repeat(64)).unwrap(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "explicit branch choice",
        command,
    )
    .unwrap()
}
fn apply(p: &FiniteProject, key: &str, command: FiniteCommand) -> FiniteProject {
    FiniteTransaction::apply(p, request(p, key, command))
        .unwrap()
        .into_project()
}
fn fork(p: &FiniteProject, source: &HistoryHead) -> FiniteCommand {
    FiniteCommand::ForkBranch {
        branch_id: BranchId::parse("north").unwrap(),
        label: "北方支系".into(),
        source_branch: p.active_branch(),
        source_head: source.clone(),
    }
}
fn append(changes: Vec<Change>) -> FiniteCommand {
    FiniteCommand::Language {
        action: LanguageAction::AppendSoundChanges { changes },
        sample_changes: vec![],
    }
}
fn select(id: &str) -> FiniteCommand {
    FiniteCommand::SelectBranch {
        branch_id: BranchId::parse(id).unwrap(),
    }
}

#[test]
fn both_profiles_fork_from_saved_old_state_and_reopen_independent_continuations() {
    for (profile, noun) in [
        (ProfileId::AgglutinativeV1, Noun::Child),
        (ProfileId::IsolatingSvoV1, Noun::Bird),
    ] {
        let (r0, root_req) = root(profile);
        let mut voice = FiniteRequest::new(
            r0.project_id().clone(),
            r0.language_id().clone(),
            "voice",
            OperationId::new("voice").unwrap(),
            RunId::new("voice").unwrap(),
            Some(FiniteAuthorityHash::parse("a".repeat(64)).unwrap()),
            Some(r0.head().clone()),
            "main voicing",
            append(vec![Change::IntervocalicVoicing]),
        )
        .unwrap();
        let main = FiniteTransaction::apply(&r0, voice.clone())
            .unwrap()
            .into_project();
        let fork_req = request(&main, "fork", fork(&main, r0.head()));
        let north0 = FiniteTransaction::apply(&main, fork_req.clone())
            .unwrap()
            .into_project();
        assert!(north0.is_branched());
        assert_eq!(north0.head(), r0.head());
        assert_eq!(north0.revisions(), main.revisions());
        assert_eq!(north0.ledger()[..main.ledger().len()], *main.ledger());
        let north = apply(
            &north0,
            "north-delete",
            append(vec![Change::FinalFrontVowelLoss]),
        );
        assert_eq!(north.revisions()[2].parent_head.as_ref(), Some(r0.head()));
        assert_eq!(north.revisions()[2].sequence, 2);
        assert_eq!(north.bootstrap_language().rules().len(), 1);
        assert_ne!(
            north.bootstrap_language().pronunciation(Lexeme::Noun(noun)),
            main.bootstrap_language().pronunciation(Lexeme::Noun(noun))
        );
        assert_eq!(
            north
                .common_ancestor(&BranchId::main(), &BranchId::parse("north").unwrap())
                .unwrap(),
            *r0.head()
        );
        assert_eq!(north.samples(), r0.samples());
        let selected = apply(&north, "select-main", select("main"));
        assert_eq!(selected.head(), main.head());
        assert_eq!(selected.revisions().last().unwrap().head, *north.head());
        assert_eq!(
            selected.bootstrap_language().report_json(),
            main.bootstrap_language().report_json()
        );
        let spelled = apply(
            &selected,
            "main-spelling",
            FiniteCommand::Language {
                action: LanguageAction::SetSpelling {
                    spelling: SpellingMode::Conservative,
                },
                sample_changes: vec![],
            },
        );
        let restored = apply(&spelled, "select-north", select("north"));
        assert_eq!(restored.head(), north.head());
        assert_eq!(
            restored.bootstrap_language().spelling_mode(),
            SpellingMode::Phonemic
        );
        assert_eq!(restored.samples(), r0.samples());
        let reopened = FiniteProject::load_objects(&restored.objects()).unwrap();
        assert_eq!(reopened.objects(), restored.objects());
        assert!(reopened.verify_extension_of(&main).is_ok());
        assert!(main.verify_extension_of(&reopened).is_err());
        for old in [root_req, voice.clone(), fork_req] {
            let retry = FiniteTransaction::apply(&reopened, old).unwrap();
            assert!(retry.is_replay());
            assert_eq!(retry.project().objects(), reopened.objects());
        }
        voice.idempotency_key = "new-v1".into();
        voice.operation_id = OperationId::new("new-v1").unwrap();
        voice.run_id = RunId::new("new-v1").unwrap();
        voice.expected_history = Some(reopened.head().clone());
        assert!(FiniteTransaction::apply(&reopened, voice).is_err());
    }
}

#[test]
fn shared_head_does_not_let_another_branch_or_schema_reuse_an_intent() {
    let (r0, _) = root(ProfileId::AgglutinativeV1);
    let north = apply(&r0, "fork", fork(&r0, r0.head()));
    let main = apply(&north, "main", select("main"));
    assert_eq!(main.head(), north.head());
    let req = request(
        &north,
        "stale-branch",
        append(vec![Change::FinalFrontVowelLoss]),
    );
    assert!(FiniteTransaction::apply(&main, req).is_err());
    let reused = request(&main, "root", select("north"));
    assert_eq!(
        FiniteTransaction::apply(&main, reused).unwrap_err(),
        FiniteError::IdempotencyConflict
    );
    let mut reused = request(&main, "reuse-operation", select("north"));
    reused.operation_id = OperationId::new("root").unwrap();
    assert_eq!(
        FiniteTransaction::apply(&main, reused).unwrap_err(),
        FiniteError::OperationConflict
    );
}

#[test]
fn v2_branch_field_is_mandatory_non_null_and_in_the_semantic_hash() {
    let (r0, _) = root(ProfileId::AgglutinativeV1);
    let req = request(&r0, "fork", fork(&r0, r0.head()));
    let mut changed = req.clone();
    changed.expected_branch = Some(BranchId::parse("other").unwrap());
    assert_ne!(req.request_hash().unwrap(), changed.request_hash().unwrap());
    for branch in [None, Some(serde_json::Value::Null)] {
        let mut value = serde_json::to_value(&req).unwrap();
        value.as_object_mut().unwrap().remove("expectedBranch");
        if let Some(v) = branch {
            value["expectedBranch"] = v;
        }
        let parsed = serde_json::from_value::<FiniteRequest>(value);
        assert!(parsed.is_err() || parsed.unwrap().validate().is_err());
    }
    let raw = serde_json::to_string(&req).unwrap();
    let duplicate = raw.replace(
        "\"expectedBranch\":\"main\"",
        "\"expectedBranch\":\"main\",\"expectedBranch\":\"north\"",
    );
    assert!(serde_json::from_str::<FiniteRequest>(&duplicate).is_err());
}

#[test]
fn all_branch_metadata_inactive_revisions_and_receipts_are_rebuilt() {
    let (r0, _) = root(ProfileId::IsolatingSvoV1);
    let p = apply(&r0, "fork", fork(&r0, r0.head()));
    let p = apply(
        &p,
        "north-change",
        append(vec![Change::FinalFrontVowelLoss]),
    );
    let p = apply(&p, "main", select("main"));
    let objects = p.objects();
    for (which, from, to) in [
        (
            "history",
            "\"activeBranch\":\"main\"",
            "\"activeBranch\":\"north\"",
        ),
        ("history", "北方支系", "forged label"),
        ("history", "FinalFrontVowelLoss", "IntervocalicVoicing"),
        (
            "ledger",
            "\"activeBranch\":\"north\"",
            "\"activeBranch\":\"main\"",
        ),
    ] {
        let mut wrong = objects.clone();
        let object = if which == "history" {
            &mut wrong.history
        } else {
            &mut wrong.ledger
        };
        let text = String::from_utf8(object.bytes().to_vec()).unwrap();
        assert!(text.contains(from));
        *object = CanonicalObject::from_bytes(text.replacen(from, to, 1).into_bytes());
        assert!(
            FiniteProject::load_objects(&wrong).is_err(),
            "{which}:{from}"
        );
    }
    assert_eq!(
        p.bootstrap_language().report_json(),
        r0.bootstrap_language().report_json()
    );
    assert_eq!(p.objects(), objects);
}
