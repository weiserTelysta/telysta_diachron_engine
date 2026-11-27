use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        Meaning, Noun, NounPhrase, Number, Polarity, Predicate, SpeechAct, Tense,
    },
};

fn request(key: &str, expected: Option<&FiniteProject>, command: FiniteCommand) -> FiniteRequest {
    FiniteRequest::new(
        ProjectId::new("finite-test").unwrap(),
        LanguageId::new("finite-test").unwrap(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        expected.map(|_| FiniteAuthorityHash::parse("a".repeat(64)).unwrap()),
        expected.map(|p| p.head().clone()),
        "explicit author choice",
        command,
    )
    .unwrap()
}
fn root_request(seed: u64, changes: Vec<SampleChange>) -> FiniteRequest {
    request(
        "root",
        None,
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot {
                spec: RootSpec::new(seed, "test creative origin", SpellingMode::Phonemic).unwrap(),
            },
            sample_changes: changes,
        },
    )
}
fn root() -> FiniteProject {
    FiniteTransaction::create(root_request(42, vec![]))
        .unwrap()
        .into_project()
}
fn append(prior: &FiniteProject) -> FiniteProject {
    FiniteTransaction::apply(
        prior,
        request(
            "append",
            Some(prior),
            FiniteCommand::Language {
                action: LanguageAction::AppendSoundChanges {
                    changes: vec![BuiltinChange::FinalFrontVowelLoss],
                },
                sample_changes: vec![],
            },
        ),
    )
    .unwrap()
    .into_project()
}
fn meaning() -> Meaning {
    Meaning {
        subject: NounPhrase {
            noun: Noun::Hunter,
            number: Number::Plural,
        },
        predicate: Predicate::See,
        object: Some(NounPhrase {
            noun: Noun::Child,
            number: Number::Singular,
        }),
        polarity: Polarity::Negative,
        tense: Tense::Past,
        speech_act: SpeechAct::Statement,
    }
}
fn modify(
    object: &CanonicalObject,
    change: impl FnOnce(&mut serde_json::Value),
) -> CanonicalObject {
    let mut value: serde_json::Value = serde_json::from_slice(object.bytes()).unwrap();
    change(&mut value);
    CanonicalObject::from_bytes(serde_json::to_vec(&value).unwrap())
}

#[test]
fn canonical_root_reopens_and_seed_is_lossless_string() {
    let root = FiniteTransaction::create(root_request(u64::MAX, vec![]))
        .unwrap()
        .into_project();
    assert_eq!(root.root_spec().seed(), u64::MAX);
    assert_eq!(root.revisions()[0].run_evidence.raw_draw_budget, Some(4096));
    assert!(root.revisions()[0].run_evidence.consumed_raw_draws > 0);
    let objects = root.objects();
    let loaded = FiniteProject::load_objects_at(&objects, root.head(), root.state_hash()).unwrap();
    assert_eq!(loaded.objects(), objects);
    let text = serde_json::to_string(&root).unwrap();
    assert!(text.contains("\"seed\":\"18446744073709551615\""));

    assert_ne!(
        root.state_hash().as_str(),
        root.bootstrap_language().fingerprint()
    );
}

#[test]
fn scope_is_part_of_semantic_state_identity() {
    let a = root();
    let mut req = root_request(42, vec![]);
    req.language_id = LanguageId::new("other").unwrap();
    let b = FiniteTransaction::create(req).unwrap().into_project();
    assert_eq!(
        a.bootstrap_language().fingerprint(),
        b.bootstrap_language().fingerprint()
    );
    assert_ne!(a.state_hash(), b.state_hash());
    let mut req = root_request(42, vec![]);
    req.project_id = ProjectId::new("other").unwrap();
    let c = FiniteTransaction::create(req).unwrap().into_project();
    assert_ne!(a.state_hash(), c.state_hash());
}

#[test]
fn append_and_spelling_preserve_complete_history_prefix() {
    let a = root();
    let b = append(&a);
    assert_eq!(b.revisions()[1].parent_head.as_ref(), Some(a.head()));
    assert_ne!(a.head(), b.head());
    assert_ne!(a.state_hash(), b.state_hash());
    assert!(b.verify_extension_of(&a).is_ok());
    assert!(a.verify_extension_of(&b).is_err());
    let c = FiniteTransaction::apply(
        &b,
        request(
            "spell",
            Some(&b),
            FiniteCommand::Language {
                action: LanguageAction::SetSpelling {
                    spelling: SpellingMode::Conservative,
                },
                sample_changes: vec![],
            },
        ),
    )
    .unwrap()
    .into_project();
    assert_eq!(
        c.bootstrap_language().rules(),
        b.bootstrap_language().rules()
    );
    assert_ne!(c.state_hash(), b.state_hash());
    assert_eq!(
        c.bootstrap_language().spelling_mode(),
        SpellingMode::Conservative
    );
    assert_eq!(
        FiniteProject::load_objects(&c.objects()).unwrap().objects(),
        c.objects()
    );
}

#[test]
fn original_request_survives_reopen_and_later_commits() {
    let req = root_request(42, vec![]);
    let a = FiniteTransaction::create(req.clone())
        .unwrap()
        .into_project();
    let b = append(&a);
    let reopened = FiniteProject::load_objects(&b.objects()).unwrap();
    let replay = FiniteTransaction::apply(&reopened, req.clone()).unwrap();
    assert!(replay.is_replay());
    assert_eq!(replay.result().language_head(), a.head());
    assert_eq!(replay.project().head(), b.head());
    assert_eq!(replay.project().objects(), b.objects());
    let mut conflicting = req.clone();
    conflicting.author_reason.push('!');
    assert_eq!(
        FiniteTransaction::apply(&b, conflicting).unwrap_err(),
        FiniteError::IdempotencyConflict
    );
    let mut op_reuse = request(
        "new-key",
        Some(&b),
        FiniteCommand::Workspace {
            sample_changes: vec![],
        },
    );
    op_reuse.operation_id = req.operation_id;
    assert_eq!(
        FiniteTransaction::apply(&b, op_reuse).unwrap_err(),
        FiniteError::OperationConflict
    );
}

#[test]
fn expected_parent_and_project_scope_are_checked() {
    let a = root();
    let b = append(&a);
    let stale = request(
        "stale",
        Some(&a),
        FiniteCommand::Language {
            action: LanguageAction::SetSpelling {
                spelling: SpellingMode::Conservative,
            },
            sample_changes: vec![],
        },
    );
    assert_eq!(
        FiniteTransaction::apply(&b, stale).unwrap_err(),
        FiniteError::ExpectedHeadMismatch
    );
    let mut foreign = request(
        "foreign",
        Some(&b),
        FiniteCommand::Workspace {
            sample_changes: vec![],
        },
    );
    foreign.project_id = ProjectId::new("foreign").unwrap();
    assert!(FiniteTransaction::apply(&b, foreign).is_err());
}

#[test]
fn loaded_history_cannot_change_seed_profile_parent_or_prefix() {
    let a = root();
    let b = append(&a);
    for field in [
        "seed",
        "profile",
        "parent",
        "truncate",
        "operation",
        "request",
    ] {
        let mut objects = b.objects();
        objects.history = modify(&objects.history, |v| match field {
            "seed" => v["revisions"][0]["action"]["spec"]["seed"] = "43".into(),
            "profile" => v["revisions"][0]["action"]["spec"]["profile"] = "future.v2".into(),
            "parent" => v["revisions"][1]["parentHead"] = "f".repeat(64).into(),
            "truncate" => {
                v["revisions"].as_array_mut().unwrap().pop();
            }
            "operation" => {
                v["revisions"][1]["operationId"] = v["revisions"][0]["operationId"].clone()
            }
            _ => v["revisions"][1]["requestHash"] = "f".repeat(64).into(),
        });
        assert!(FiniteProject::load_objects(&objects).is_err(), "{field}");
    }
    assert!(FiniteProject::load_objects_at(&a.objects(), b.head(), b.state_hash()).is_err());
}

#[test]
fn proof_dependencies_ledger_and_samples_are_recomputed() {
    let root = root();
    for field in [
        "proof",
        "dependencies",
        "extraLedger",
        "ledgerResult",
        "samples",
    ] {
        let mut objects = root.objects();
        match field {
            "proof" => {
                objects.proof = modify(&objects.proof, |v| v["materialization"] = "{}".into())
            }
            "dependencies" => {
                objects.dependencies = modify(&objects.dependencies, |v| {
                    v["analysisAlgorithm"] = "changed".into()
                })
            }
            "extraLedger" => {
                objects.ledger = modify(&objects.ledger, |v| {
                    let entry = v["entries"][0].clone();
                    v["entries"].as_array_mut().unwrap().push(entry);
                })
            }
            "ledgerResult" => {
                objects.ledger = modify(&objects.ledger, |v| {
                    v["entries"][0]["result"]["resultSamples"] = "f".repeat(64).into()
                })
            }
            _ => {
                objects.samples = modify(&objects.samples, |v| {
                    v["schemaVersion"] = "future.v2".into()
                })
            }
        }
        assert!(FiniteProject::load_objects(&objects).is_err(), "{field}");
    }
}

#[test]
fn strict_loading_rejects_unknown_duplicate_and_noncanonical_seed() {
    let root = root();
    let objects = root.objects();
    let text = String::from_utf8(objects.history.bytes().to_vec()).unwrap();
    let mut invalid_history = vec![
        text.replacen(
            "\"schemaVersion\":",
            "\"surprise\":null,\"schemaVersion\":",
            1,
        ),
        text.replacen("\"sequence\":0", "\"sequence\":0,\"sequence\":0", 1),
        text.replace("\"parentHead\":null,", ""),
    ];
    for seed in ["\"042\"", "42", "\"+42\"", "\"18446744073709551616\""] {
        invalid_history.push(text.replace("\"seed\":\"42\"", &format!("\"seed\":{seed}")));
    }
    for invalid in invalid_history {
        let mut altered = objects.clone();
        altered.history = CanonicalObject::from_bytes(invalid.into_bytes());
        assert!(FiniteProject::load_objects(&altered).is_err());
    }
    let expected = objects.history.hash().clone();
    let mut altered = objects.history.bytes().to_vec();
    altered.push(b' ');
    assert!(CanonicalObject::checked(altered.clone(), &expected).is_err());
    let mut objects = objects;
    objects.history = CanonicalObject::from_bytes(altered);
    assert!(FiniteProject::load_objects(&objects).is_err());
}

#[test]
fn samples_retain_original_source_and_analysis_while_current_results_derive() {
    let base = root();
    let sentence = base
        .bootstrap_language()
        .realize(&meaning())
        .unwrap()
        .surface();
    let changes = vec![
        SampleChange::Add {
            id: "surface".into(),
            input: SampleInput::SurfaceText {
                text: sentence.clone(),
            },
            annotation: "annotation is non-authoritative".into(),
            source: SourceBinding::Existing {
                head: base.head().clone(),
            },
        },
        SampleChange::Add {
            id: "meaning".into(),
            input: SampleInput::MeaningRequest { meaning: meaning() },
            annotation: String::new(),
            source: SourceBinding::BindToResult,
        },
    ];
    let with_samples = FiniteTransaction::apply(
        &base,
        request(
            "samples",
            Some(&base),
            FiniteCommand::Workspace {
                sample_changes: changes,
            },
        ),
    )
    .unwrap()
    .into_project();
    assert_eq!(with_samples.head(), base.head());
    assert_eq!(with_samples.state_hash(), base.state_hash());
    assert_eq!(with_samples.objects().history, base.objects().history);
    assert_eq!(with_samples.objects().proof, base.objects().proof);
    assert_ne!(with_samples.objects().samples, base.objects().samples);
    assert!(matches!(
        with_samples.ledger().last().unwrap().result,
        LedgerResult::WorkspaceCommit { .. }
    ));
    let evolved = append(&with_samples);
    assert_eq!(evolved.samples(), with_samples.samples());
    assert_eq!(
        evolved.samples()[0].input,
        SampleInput::SurfaceText { text: sentence }
    );
    let current = evolved.current_samples().unwrap();
    assert!(matches!(
        evolved.samples()[0].original_evaluation,
        SampleEvaluation::Accepted { .. }
    ));
    assert!(matches!(
        current[0].evaluation,
        SampleEvaluation::Gap { .. }
    ));
    assert!(matches!(
        current[1].evaluation,
        SampleEvaluation::Accepted { .. }
    ));
    assert_eq!(current[0].source_head, *base.head());
    assert_eq!(current[0].current_head, *evolved.head());
    assert_eq!(
        FiniteProject::load_objects(&evolved.objects())
            .unwrap()
            .objects(),
        evolved.objects()
    );
}

#[test]
fn unsupported_meaning_cannot_be_admitted_as_gap_or_by_annotation() {
    let mut unsupported = meaning();
    unsupported.speech_act = SpeechAct::Question;
    let req = root_request(
        42,
        vec![SampleChange::Add {
            id: "invalid".into(),
            input: SampleInput::MeaningRequest {
                meaning: unsupported,
            },
            annotation: "pretend this is supported".into(),
            source: SourceBinding::BindToResult,
        }],
    );
    assert!(FiniteTransaction::create(req).is_err());
    let mut unsupported = meaning();
    unsupported.object = None;
    let req = root_request(
        42,
        vec![SampleChange::Add {
            id: "invalid".into(),
            input: SampleInput::MeaningRequest {
                meaning: unsupported,
            },
            annotation: String::new(),
            source: SourceBinding::BindToResult,
        }],
    );
    assert!(FiniteTransaction::create(req).is_err());
    let req = root_request(
        42,
        vec![SampleChange::Add {
            id: "surface".into(),
            input: SampleInput::SurfaceText {
                text: "  exact UTF8 原文\n".into(),
            },
            annotation: String::new(),
            source: SourceBinding::BindToResult,
        }],
    );
    let valid = FiniteTransaction::create(req).unwrap().into_project();
    assert!(matches!(
        valid.samples()[0].original_evaluation,
        SampleEvaluation::Gap { .. }
    ));
    assert_eq!(valid.samples()[0].source_head, *valid.head());
}

#[test]
fn sample_input_changes_are_in_request_hash_and_sources_must_exist() {
    let root = root();
    let mut req = request(
        "add",
        Some(&root),
        FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Add {
                id: "a".into(),
                input: SampleInput::SurfaceText {
                    text: "original".into(),
                },
                annotation: String::new(),
                source: SourceBinding::BindToResult,
            }],
        },
    );
    let first = req.request_hash().unwrap();
    if let FiniteCommand::Workspace { sample_changes } = &mut req.command {
        if let SampleChange::Add { annotation, .. } = &mut sample_changes[0] {
            annotation.push_str("changed");
        }
    }
    assert_ne!(first, req.request_hash().unwrap());
    if let FiniteCommand::Workspace { sample_changes } = &mut req.command {
        if let SampleChange::Add { source, .. } = &mut sample_changes[0] {
            *source = SourceBinding::Existing {
                head: HistoryHead::parse("f".repeat(64)).unwrap(),
            };
        }
    }
    assert!(FiniteTransaction::apply(&root, req).is_err());
}

#[test]
fn source_analysis_tampering_and_noop_workspace_are_rejected() {
    let base = root();
    let add = SampleChange::Add {
        id: "s".into(),
        input: SampleInput::MeaningRequest { meaning: meaning() },
        annotation: "note".into(),
        source: SourceBinding::BindToResult,
    };
    let req = request(
        "add",
        Some(&base),
        FiniteCommand::Workspace {
            sample_changes: vec![add.clone()],
        },
    );
    let project = FiniteTransaction::apply(&base, req).unwrap().into_project();
    let mut objects = project.objects();
    objects.samples = modify(&objects.samples, |v| {
        v["samples"][0]["originalEvaluation"]["evidenceJson"] = "{}".into()
    });
    assert!(FiniteProject::load_objects(&objects).is_err());
    assert!(FiniteTransaction::apply(
        &project,
        request(
            "noop",
            Some(&project),
            FiniteCommand::Workspace {
                sample_changes: vec![]
            }
        )
    )
    .is_err());
    assert!(FiniteTransaction::apply(
        &base,
        request(
            "cancel",
            Some(&base),
            FiniteCommand::Workspace {
                sample_changes: vec![add, SampleChange::Remove { id: "s".into() }]
            }
        )
    )
    .is_err());
    let mut objects = project.objects();
    objects.ledger = modify(&objects.ledger, |v| {
        v["entries"].as_array_mut().unwrap().pop();
    });
    assert!(FiniteProject::load_objects(&objects).is_err());
}

#[test]
fn run_evidence_is_replayed_but_execution_identity_is_not_language_semantics() {
    let a = root();
    let mut req = root_request(42, vec![]);
    req.operation_id = OperationId::new("different-operation").unwrap();
    req.run_id = RunId::new("different-run").unwrap();
    req.idempotency_key = "different-key".into();
    let b = FiniteTransaction::create(req).unwrap().into_project();
    assert_eq!(a.state_hash(), b.state_hash());
    assert_ne!(a.head(), b.head());
    assert!(b.verify_extension_of(&a).is_err());
    assert_eq!(
        a.lexeme_id(telysta_core::preview::Lexeme::Noun(Noun::Child)),
        b.lexeme_id(telysta_core::preview::Lexeme::Noun(Noun::Child))
    );
    let mut objects = a.objects();
    objects.history = modify(&objects.history, |v| {
        v["revisions"][0]["runEvidence"]["consumedRawDraws"] = 0.into()
    });
    assert!(FiniteProject::load_objects(&objects).is_err());
}

#[test]
fn removed_sample_identity_cannot_be_reused_to_rewrite_provenance() {
    let base = root();
    let add = SampleChange::Add {
        id: "immutable-id".into(),
        input: SampleInput::SurfaceText {
            text: "original".into(),
        },
        annotation: String::new(),
        source: SourceBinding::BindToResult,
    };
    let first = FiniteTransaction::apply(
        &base,
        request(
            "add",
            Some(&base),
            FiniteCommand::Workspace {
                sample_changes: vec![add.clone()],
            },
        ),
    )
    .unwrap()
    .into_project();
    let removed = FiniteTransaction::apply(
        &first,
        request(
            "remove",
            Some(&first),
            FiniteCommand::Workspace {
                sample_changes: vec![SampleChange::Remove {
                    id: "immutable-id".into(),
                }],
            },
        ),
    )
    .unwrap()
    .into_project();
    assert!(removed.samples().is_empty());
    assert!(FiniteTransaction::apply(
        &removed,
        request(
            "rewrite",
            Some(&removed),
            FiniteCommand::Workspace {
                sample_changes: vec![add]
            }
        )
    )
    .is_err());
    assert_eq!(
        FiniteProject::load_objects(&removed.objects())
            .unwrap()
            .objects(),
        removed.objects()
    );
}

#[test]
fn request_hash_excludes_ledger_key_and_execution_ids_but_binds_input() {
    let req = root_request(42, vec![]);
    let project = FiniteTransaction::create(req.clone())
        .unwrap()
        .into_project();
    let mut retry = req.clone();
    retry.operation_id = OperationId::new("new-execution-operation").unwrap();
    retry.run_id = RunId::new("new-execution-run").unwrap();
    assert_eq!(req.request_hash().unwrap(), retry.request_hash().unwrap());
    let tx = FiniteTransaction::apply(&project, retry.clone()).unwrap();
    assert!(tx.is_replay());
    assert_eq!(tx.project().objects(), project.objects());
    retry.idempotency_key = "other-index".into();
    assert_eq!(req.request_hash().unwrap(), retry.request_hash().unwrap());
    retry.author_reason.push('!');
    assert_ne!(req.request_hash().unwrap(), retry.request_hash().unwrap());
}

#[test]
fn source_binding_rejects_discarded_unknown_fields_and_request_requires_nulls() {
    for invalid in [
        r#"{"kind":"bindToResult","surprise":true}"#,
        r#"{"kind":"bindToResult","head":null}"#,
        r#"{"kind":"bindToResult","kind":"bindToResult"}"#,
    ] {
        assert!(
            serde_json::from_str::<SourceBinding>(invalid).is_err(),
            "{invalid}"
        );
    }
    assert!(serde_json::from_str::<SourceBinding>(r#"{"kind":"bindToResult"}"#).is_ok());
    let req = root_request(
        42,
        vec![SampleChange::Add {
            id: "sample".into(),
            input: SampleInput::SurfaceText {
                text: "original".into(),
            },
            annotation: String::new(),
            source: SourceBinding::BindToResult,
        }],
    );
    let raw = serde_json::to_string(&req).unwrap();
    for field in ["expectedAuthority", "expectedHistory"] {
        let missing = raw.replace(&format!("\"{field}\":null,"), "");
        assert_ne!(missing, raw);
        assert!(serde_json::from_str::<FiniteRequest>(&missing).is_err());
    }
    let invalid = raw.replace(
        "\"kind\":\"bindToResult\"",
        "\"kind\":\"bindToResult\",\"surprise\":true",
    );
    assert!(serde_json::from_str::<FiniteRequest>(&invalid).is_err());
}
