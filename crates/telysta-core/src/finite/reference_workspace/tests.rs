//! Private reducer tests. These do not exercise a formal v6 writer or prove
//! saved DAG ownership. Actual old SampleRecords are used as source fixtures.
use super::*;
use crate::{
    execution_identity::{OperationId, RunId},
    finite::{
        BranchId, FiniteCommand, FiniteRequest, FiniteTransaction, LanguageAction, LanguageId,
    },
    preview::{
        history::SpellingMode,
        lexical::{reference::NamingBinding, LexemeId},
    },
};

fn project() -> ProjectId {
    ProjectId::new("workspace-reducer").unwrap()
}
fn entity(key: &str) -> ReferentId {
    ReferentId::new(project(), key).unwrap()
}
fn scene(key: &str) -> SceneId {
    SceneId::new(project(), key).unwrap()
}
fn line(key: &str) -> LineId {
    LineId::new(project(), key).unwrap()
}
fn at(n: usize) -> DecisionContext {
    DecisionContext {
        head: HistoryHead::parse("0".repeat(64)).unwrap(),
        branch: BranchId::main(),
        operation_id: OperationId::new(format!("op-{n}")).unwrap(),
        run_id: RunId::new(format!("run-{n}")).unwrap(),
        reason: "作者明确决定".into(),
    }
}
fn source() -> SampleRecord {
    FiniteTransaction::create(
        FiniteRequest::new(
            project(),
            LanguageId::new("workspace-reducer").unwrap(),
            "root",
            OperationId::new("root").unwrap(),
            RunId::new("root").unwrap(),
            None,
            None,
            "root",
            FiniteCommand::Language {
                action: LanguageAction::CreateRoot {
                    spec: RootSpec::new(42, "source fixture", SpellingMode::Phonemic).unwrap(),
                },
                sample_changes: vec![SampleChange::Add {
                    id: "original".into(),
                    input: SampleInput::SurfaceText {
                        text: "weiser".into(),
                    },
                    annotation: "原注释".into(),
                    source: SourceBinding::BindToResult,
                }],
            },
        )
        .unwrap(),
    )
    .unwrap()
    .into_project()
    .samples()[0]
        .clone()
}
fn request(id: &str, lines: Vec<SceneLineRequest>) -> SaveScene {
    SaveScene {
        id: scene(id),
        expected_revision: None,
        label: id.into(),
        annotation: "场景说明不参与台词解析".into(),
        lines,
    }
}
fn existing(source: &SampleRecord, id: &str) -> SceneLineRequest {
    SceneLineRequest {
        id: line(id),
        source: SceneSource::UseExistingSource {
            source_id: source.id.clone(),
            expected_source_hash: super::super::canon::source_hash(source),
        },
    }
}
fn fresh(id: &str, line_id: &str, template: &SampleRecord) -> SceneLineRequest {
    SceneLineRequest {
        id: line(line_id),
        source: SceneSource::NewSource {
            source: NewSceneSource {
                id: id.into(),
                input: template.input.clone(),
                annotation: template.annotation.clone(),
                source: SourceBinding::BindToResult,
            },
        },
    }
}
fn save(
    workspace: &ReferenceWorkspace,
    request: &SaveScene,
    n: usize,
    external: &[SampleRecord],
) -> Result<ReferenceWorkspace, FiniteError> {
    let template = source();
    // Fixture plans reuse the exact original input/head/evaluation, changing
    // only the declared new id. The future aggregate owns real source building.
    workspace.save_scene(
        request,
        at(n),
        &external.iter().map(|r| r.id.clone()).collect(),
        |input| {
            if input.input != template.input || input.annotation != template.annotation {
                return Err(invalid("unsupported fixture input"));
            }
            let mut record = template.clone();
            record.id = input.id.clone();
            Ok(record)
        },
        |id| Ok(external.iter().find(|r| r.id == id).cloned()),
    )
}

#[test]
fn metadata_edits_preserve_referent_and_old_context_but_take_new_display_snapshot() {
    let empty = ReferenceWorkspace::empty(project());
    let first = empty
        .declare(
            entity("a"),
            "old label".into(),
            "old definition".into(),
            at(1),
        )
        .unwrap();
    let first = first
        .declare(entity("b"), "B".into(), "".into(), at(2))
        .unwrap();
    let name = LexemeId::new(LanguageId::new("workspace-reducer").unwrap(), "name").unwrap();
    let input = ContextInput {
        speaker: Some(entity("a")),
        addressee: Some(entity("b")),
        names: vec![NamingBinding {
            name,
            referent: entity("a"),
        }],
    };
    let old = first.snapshot_context(input.clone()).unwrap();
    let old_bytes = json(&old);
    let old_revision = first.referent(&entity("a")).unwrap().id.clone();
    let current = first
        .update_referent(
            entity("a"),
            &old_revision,
            "new label".into(),
            "new definition".into(),
            at(3),
        )
        .unwrap();
    let new = current.snapshot_context(input).unwrap();
    assert_eq!(old.input, new.input);
    assert_eq!(
        old.context(&project()).unwrap(),
        new.context(&project()).unwrap()
    );
    assert_eq!(old.referents[0].label, "old label");
    assert_eq!(new.referents[0].label, "new label");
    assert_ne!(json(&old), json(&new));
    assert_eq!(json(&old), old_bytes);
    assert_ne!(first.object(), current.object());
    assert!(current
        .update_referent(entity("a"), &old_revision, "stale".into(), "".into(), at(4))
        .is_err());
    assert_eq!(first.referent(&entity("a")).unwrap().label, "old label");
}
#[test]
fn refs_and_revisions_have_separate_cumulative_budgets_and_failure_is_immutable() {
    let mut w = ReferenceWorkspace::empty(project());
    for n in 0..128 {
        w = w
            .declare(
                entity(&format!("r-{n}")),
                format!("ref{n}"),
                "".into(),
                at(n),
            )
            .unwrap();
    }
    let before = w.object();
    assert!(w
        .declare(entity("over"), "label".into(), "".into(), at(129))
        .is_err());
    assert_eq!(w.object(), before);
    for n in 0..128 {
        let id = entity(&format!("r-{n}"));
        w = w
            .update_referent(
                id.clone(),
                &w.referent(&id).unwrap().id,
                format!("updated{n}"),
                "".into(),
                at(n + 129),
            )
            .unwrap();
    }
    let before = w.object();
    let id = entity("r-0");
    assert!(w
        .update_referent(
            id.clone(),
            &w.referent(&id).unwrap().id,
            "over".into(),
            "".into(),
            at(300)
        )
        .is_err());
    assert_eq!(w.object(), before);
}
#[test]
fn registry_snapshot_rejects_unknown_foreign_and_duplicate_inputs_and_normalizes_pairs() {
    let w = ReferenceWorkspace::empty(project())
        .declare(entity("a"), "A".into(), "".into(), at(1))
        .unwrap();
    let invalid_context = ContextInput {
        speaker: Some(entity("b")),
        addressee: None,
        names: vec![],
    };
    assert!(w.snapshot_context(invalid_context).is_err());
    let foreign = ReferentId::new(ProjectId::new("other").unwrap(), "a").unwrap();
    assert!(w.declare(foreign, "A".into(), "".into(), at(2)).is_err());
    assert!(w
        .declare(entity("a"), "another".into(), "".into(), at(2))
        .is_err());
    let language = LanguageId::new("workspace-reducer").unwrap();
    let pairs = vec![
        NamingBinding {
            name: LexemeId::new(language.clone(), "n1").unwrap(),
            referent: entity("a"),
        },
        NamingBinding {
            name: LexemeId::new(language, "n2").unwrap(),
            referent: entity("a"),
        },
    ];
    let mut reversed = pairs.clone();
    reversed.reverse();
    let input = |names| ContextInput {
        speaker: Some(entity("a")),
        addressee: Some(entity("a")),
        names,
    };
    assert_eq!(
        w.snapshot_context(input(pairs.clone())).unwrap(),
        w.snapshot_context(input(reversed)).unwrap()
    );
    assert!(w
        .snapshot_context(input(vec![pairs[0].clone(), pairs[0].clone()]))
        .is_err());
}
#[test]
fn source_pool_preserves_exact_original_after_working_removal_and_reuses_without_remint() {
    let source = source();
    let w = ReferenceWorkspace::empty(project());
    let first = save(
        &w,
        &request("s1", vec![existing(&source, "l1")]),
        1,
        std::slice::from_ref(&source),
    )
    .unwrap();
    assert_eq!(first.source(&source.id).unwrap(), &source);
    let old = first.scenes[0].clone();
    let mut edit = request("s1", vec![existing(&source, "l1"), existing(&source, "l2")]);
    edit.expected_revision = Some(old.id.clone());
    let next = save(&first, &edit, 2, &[]).unwrap();
    assert_eq!(next.sources.len(), 1);
    assert_eq!(next.scenes[0], old);
    assert_eq!(next.source(&source.id).unwrap(), &source);
    assert!(save(
        &ReferenceWorkspace::empty(project()),
        &request("new", vec![existing(&source, "new")]),
        1,
        &[]
    )
    .is_err());
}
#[test]
fn changing_source_requires_new_id_and_never_rewrites_old_scene_or_source() {
    let template = source();
    let w = ReferenceWorkspace::empty(project());
    let first = save(
        &w,
        &request("s1", vec![fresh("new-one", "line", &template)]),
        1,
        &[],
    )
    .unwrap();
    let old = first.scenes[0].clone();
    let original = first.source("new-one").unwrap().clone();
    let mut edit = request("s1", vec![fresh("new-two", "line", &template)]);
    edit.expected_revision = Some(old.id.clone());
    let next = save(&first, &edit, 2, &[]).unwrap();
    assert_eq!(next.scenes[0], old);
    assert_eq!(next.source("new-one").unwrap(), &original);
    assert_ne!(
        next.scenes[0].lines[0].source_hash,
        next.scenes[1].lines[0].source_hash
    );
    let mut reused = edit.clone();
    reused.lines[0] = fresh("new-one", "line", &template);
    assert!(save(&first, &reused, 2, &[]).is_err());
    assert!(save(
        &w,
        &request("other", vec![fresh("original", "new", &template)]),
        1,
        std::slice::from_ref(&template)
    )
    .is_err());
}
#[test]
fn line_ownership_survives_removal_and_different_scenes_need_distinct_line_ids() {
    let source = source();
    let w = ReferenceWorkspace::empty(project());
    let first = save(
        &w,
        &request("s1", vec![existing(&source, "shared")]),
        1,
        std::slice::from_ref(&source),
    )
    .unwrap();
    let mut empty = request("s1", vec![]);
    empty.expected_revision = Some(first.scenes[0].id.clone());
    let removed = save(&first, &empty, 2, &[]).unwrap();
    assert!(save(
        &removed,
        &request("s2", vec![existing(&source, "shared")]),
        3,
        &[]
    )
    .is_err());
    let second = save(
        &removed,
        &request("s2", vec![existing(&source, "different")]),
        3,
        &[],
    )
    .unwrap();
    assert_eq!(second.sources.len(), 1);
    let mut restore = request("s1", vec![existing(&source, "shared")]);
    restore.expected_revision = Some(removed.scene(&scene("s1")).unwrap().id.clone());
    assert!(save(&second, &restore, 4, &[]).is_ok());
}
#[test]
fn scene_cas_duplicate_rows_wrong_hash_and_conflicting_retained_copies_are_rejected() {
    let source = source();
    let w = ReferenceWorkspace::empty(project());
    let first = save(
        &w,
        &request("s1", vec![existing(&source, "l1")]),
        1,
        std::slice::from_ref(&source),
    )
    .unwrap();
    assert!(save(&first, &request("s1", vec![]), 2, &[]).is_err());
    assert!(save(
        &w,
        &request("s1", vec![existing(&source, "l1"), existing(&source, "l1")]),
        1,
        std::slice::from_ref(&source)
    )
    .is_err());
    let mut wrong = existing(&source, "wrong");
    if let SceneSource::UseExistingSource {
        expected_source_hash,
        ..
    } = &mut wrong.source
    {
        *expected_source_hash = ObjectHash::parse("f".repeat(64)).unwrap();
    }
    assert!(save(
        &w,
        &request("s1", vec![wrong]),
        1,
        std::slice::from_ref(&source)
    )
    .is_err());
    let mut changed = source.clone();
    changed.annotation = "changed".into();
    let mut edit = request("s1", vec![existing(&source, "l1")]);
    edit.expected_revision = Some(first.scenes[0].id.clone());
    assert!(save(&first, &edit, 2, &[changed]).is_err());
}
#[test]
fn scene_line_and_revision_capacities_count_ever_minted_ids() {
    let source = source();
    let mut w = ReferenceWorkspace::empty(project());
    for n in 0..16 {
        let lines = (0..16)
            .map(|i| existing(&source, &format!("l-{n}-{i}")))
            .collect();
        w = save(
            &w,
            &request(&format!("s{n}"), lines),
            n,
            std::slice::from_ref(&source),
        )
        .unwrap();
    }
    assert!(save(&w, &request("scene-over", vec![]), 17, &[]).is_err());
    let mut edit = request("s0", vec![existing(&source, "new-257")]);
    edit.expected_revision = Some(w.scene(&scene("s0")).unwrap().id.clone());
    assert!(save(&w, &edit, 18, &[]).is_err());
    for n in 16..64 {
        let mut edit = request("s0", vec![]);
        edit.expected_revision = Some(w.scene(&scene("s0")).unwrap().id.clone());
        w = save(&w, &edit, n, &[]).unwrap();
    }
    let mut over = request("s0", vec![]);
    over.expected_revision = Some(w.scene(&scene("s0")).unwrap().id.clone());
    assert!(save(&w, &over, 65, &[]).is_err());
}
#[test]
fn scene_source_capacity_counts_first_anchor_and_new_sources_but_reuse_is_free() {
    let template = source();
    let mut w = ReferenceWorkspace::empty(project());
    for n in 0..8 {
        let lines = (0..16)
            .map(|i| fresh(&format!("src-{n}-{i}"), &format!("line-{n}-{i}"), &template))
            .collect();
        w = save(&w, &request(&format!("s{n}"), lines), n, &[]).unwrap();
    }
    assert_eq!(w.sources.len(), 128);
    assert!(save(
        &w,
        &request("new", vec![fresh("source-over", "new-line", &template)]),
        9,
        &[]
    )
    .is_err());
    let mut reuse = request("s0", vec![existing(&w.sources[0], "line-0-0")]);
    reuse.expected_revision = Some(w.scene(&scene("s0")).unwrap().id.clone());
    let next = save(&w, &reuse, 10, &[]).unwrap();
    assert_eq!(next.sources.len(), 128);
}
#[test]
fn closed_wire_rejects_cached_sources_missing_expected_null_and_foreign_line_ids() {
    let source = source();
    let request = request("s1", vec![existing(&source, "l1")]);
    let mut value = serde_json::to_value(&request).unwrap();
    assert!(serde_json::from_value::<SaveScene>(value.clone()).is_ok());
    value.as_object_mut().unwrap().remove("expectedRevision");
    assert!(serde_json::from_value::<SaveScene>(value).is_err());
    assert!(serde_json::from_str::<SceneSource>(r#"{"kind":"newSource","record":{}}"#).is_err());
    let mut foreign = request.clone();
    foreign.lines[0].id = LineId::new(ProjectId::new("elsewhere").unwrap(), "l1").unwrap();
    assert!(save(
        &ReferenceWorkspace::empty(project()),
        &foreign,
        1,
        &[source]
    )
    .is_err());
    assert!(SceneId::new(project(), "a/b").is_err());
    assert!(LineId::new(project(), "台词").is_err());
    assert!(serde_json::from_str::<SceneId>(
        r#"{"projectId":"telysta:project:workspace-reducer","key":"x","label":"hidden"}"#
    )
    .is_err());
}

#[test]
fn source_reuse_within_atomic_scene_is_order_independent_and_resolver_must_match_id() {
    let template = source();
    let w = ReferenceWorkspace::empty(project());
    let mut declared = template.clone();
    declared.id = "fresh".into();
    let r = request(
        "new",
        vec![
            existing(&declared, "first"),
            fresh("fresh", "second", &template),
        ],
    );
    let saved = save(&w, &r, 1, &[]).unwrap();
    assert_eq!(saved.sources.len(), 1);
    assert_eq!(saved.scenes[0].lines[0].source_id, "fresh");
    assert_eq!(
        saved.scenes[0].lines[0].source_hash,
        saved.scenes[0].lines[1].source_hash
    );
    let mut bad = template.clone();
    bad.id = "different".into();
    let bad_request = request("bad", vec![existing(&template, "line")]);
    assert!(w
        .save_scene(
            &bad_request,
            at(1),
            &BTreeSet::new(),
            |_| unreachable!(),
            |_| Ok(Some(bad.clone()))
        )
        .is_err());
}
