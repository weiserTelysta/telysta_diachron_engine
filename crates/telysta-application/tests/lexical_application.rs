use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use telysta_application::finite::{
    finite_project, FiniteApplicationError, REQUEST_SCHEMA, REQUEST_SCHEMA_V5,
};
use telysta_core::{
    execution_identity::{OperationId, ProjectId, RunId},
    finite::*,
    preview::{
        history::{BuiltinChange, SpellingMode},
        lexical::*,
        phonology::Segment,
        sound_design::{RootShape, SoundDesign},
        Meaning, Noun, NounPhrase, Number, Polarity, Predicate, ProfileId, SpeechAct, Tense,
    },
};
use telysta_storage::finite::{FiniteProjectStore, LoadedFiniteProject};
static COUNTER: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!(
            "telysta-lexical-app-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        )))
    }
    fn store(&self) -> FiniteProjectStore {
        FiniteProjectStore::new(&self.0).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    fn walk(root: &Path, at: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for e in fs::read_dir(at).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out)
            } else {
                out.insert(p.strip_prefix(root).unwrap().into(), fs::read(p).unwrap());
            }
        }
    }
    walk(root, root, &mut out);
    out
}
fn invoke(raw: Value) -> Result<Value, FiniteApplicationError> {
    finite_project(&raw.to_string()).map(|r| serde_json::to_value(r.data).unwrap())
}
fn submit(t: &Temp, r: &FiniteRequest) -> Value {
    invoke(json!({"schemaVersion":REQUEST_SCHEMA,"query":null,"action":{"kind":"submit","projectRoot":t.0,"request":r}})).unwrap()
}
fn open(t: &Temp) -> Value {
    invoke(json!({"schemaVersion":REQUEST_SCHEMA,"query":null,"action":{"kind":"open","projectRoot":t.0}})).unwrap()
}
fn read_request(t: &Temp, loaded: &LoadedFiniteProject, action: Value) -> Value {
    json!({"schemaVersion":REQUEST_SCHEMA_V5,"projectRoot":t.0,"projectId":loaded.project.project_id(),"languageId":loaded.project.language_id(),"expectedAuthority":loaded.authority,"action":action})
}
fn read(t: &Temp, action: Value) -> Value {
    invoke(read_request(t, &t.store().load().unwrap(), action)).unwrap()
}
fn request(p: &LoadedFiniteProject, key: &str, c: FiniteCommand) -> FiniteRequest {
    FiniteRequest::lexical_request(
        &p.project,
        p.authority.clone(),
        key,
        OperationId::new(key).unwrap(),
        RunId::new(key).unwrap(),
        "作者明确提交",
        c,
    )
    .unwrap()
}
fn commit(t: &Temp, key: &str, c: FiniteCommand) -> Value {
    submit(t, &request(&t.store().load().unwrap(), key, c))
}
fn language(action: LanguageAction) -> FiniteCommand {
    FiniteCommand::Language {
        action,
        sample_changes: vec![],
    }
}
fn root(t: &Temp, profile: ProfileId, configured: bool) -> FiniteRequest {
    let spec = if configured {
        RootSpec::configured(
            profile,
            42,
            "author seed",
            SpellingMode::Phonemic,
            SoundDesign::all_sounds([(RootShape::Cvcv, 1)]),
        )
        .unwrap()
    } else {
        RootSpec::for_profile(profile, 42, "author seed", SpellingMode::Phonemic).unwrap()
    };
    let r = FiniteRequest::new(
        ProjectId::new("lexical-app").unwrap(),
        LanguageId::new("lexical-app").unwrap(),
        "root",
        OperationId::new("root").unwrap(),
        RunId::new("root").unwrap(),
        None,
        None,
        "root",
        FiniteCommand::Language {
            action: LanguageAction::CreateRoot { spec },
            sample_changes: vec![SampleChange::Add {
                id: "name".into(),
                input: SampleInput::SurfaceText {
                    text: "weiser".into(),
                },
                annotation: "原文尚未确定读音 ``` <script>".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    )
    .unwrap();
    submit(t, &r);
    r
}
fn enable(t: &Temp) {
    commit(
        t,
        "enable",
        language(LanguageAction::EnableLexicon {
            spec: LexicalContract::current(),
        }),
    );
}
fn prepare(t: &Temp, key: &str, phones: Vec<Segment>) -> FiniteCommand {
    let r = read(
        t,
        json!({"kind":"prepareNoun","stableKey":key,"formation":{"kind":"root","phones":phones,"animate":true},"label":format!("label {key}"),"definition":"作者定义"}),
    );
    serde_json::from_value(r["lexical"]["preparedCommand"].clone()).unwrap()
}
fn sense_of(c: &FiniteCommand) -> SenseRef {
    let FiniteCommand::Language {
        action: LanguageAction::CoinNoun { request },
        ..
    } = c
    else {
        panic!()
    };
    SenseRef::Authored {
        id: request.sense_id.clone(),
    }
}
fn phrase(sense: SenseRef, number: Number) -> LexicalNounPhrase {
    LexicalNounPhrase {
        nominal: NominalExpr::Sense { sense },
        number,
    }
}
fn meaning(t: &Temp, subject: SenseRef) -> LexicalMeaning {
    let p = t.store().load().unwrap();
    LexicalMeaning {
        subject: phrase(subject, Number::Singular),
        predicate: p
            .project
            .lexical_component()
            .unwrap()
            .predicate(Predicate::Sleep),
        object: None,
        polarity: Polarity::Negative,
        tense: Tense::Past,
        speech_act: SpeechAct::Statement,
    }
}
fn read_input(t: &Temp, input: SampleInput) -> Value {
    let p = t.store().load().unwrap();
    read(
        t,
        json!({"kind":"evaluate","head":p.project.head(),"input":input}),
    )
}
fn catalogue_sense<'a>(r: &'a Value, sense: &SenseRef) -> &'a Value {
    let id = serde_json::to_value(sense).unwrap();
    r["lexical"]["catalog"]["senses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["reference"] == id)
        .unwrap()
}

#[test]
fn author_workflow_all_profiles_roots_previews_commit_reopen_and_exact_retry() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        for configured in [false, true] {
            let t = Temp::new();
            let original = root(&t, profile, configured);
            let raw_source = t.store().load().unwrap().project.samples()[0].clone();
            let baseline = files(&t.0);
            let before = read(&t, json!({"kind":"catalog"}));
            assert_eq!(
                before["schemaVersion"],
                "telysta-finite-project-response.v7"
            );
            assert_eq!(before["writeContext"]["lexicalEnabled"], false);
            assert_eq!(files(&t.0), baseline);
            enable(&t);
            let r = open(&t);
            assert_eq!(r["writeContext"]["commandSchema"], COMMAND_SCHEMA_V5);
            assert_eq!(r["writeContext"]["hasCanonHistory"], false);
            let baseline = files(&t.0);
            let command = prepare(&t, "word", vec![Segment::L, Segment::E]);
            let sense = sense_of(&command);
            assert_eq!(files(&t.0), baseline);
            let m = meaning(&t, sense.clone());
            let p = t.store().load().unwrap();
            let proposed = request(&p, "coin", command);
            let preview = read(
                &t,
                json!({"kind":"previewChange","request":proposed,"meaning":m}),
            );
            let impact = &preview["lexical"]["impact"];
            assert_eq!(
                impact["sentenceBefore"]["evaluation"]["code"],
                "senseUnavailableAtHead"
            );
            assert_eq!(impact["sentenceAfter"]["evaluation"]["kind"], "accepted");
            assert_eq!(files(&t.0), baseline);
            assert_eq!(impact["senses"].as_array().unwrap().len(), 17);
            let saved = submit(&t, &proposed);
            assert_eq!(saved["historyHead"], impact["after"]["historyHead"]);
            assert_eq!(
                saved["stateSemanticHash"],
                impact["after"]["stateSemanticHash"]
            );
            assert!(saved["projectionError"].is_null());
            assert_eq!(catalogue_sense(&saved, &sense)["singular"]["surface"], "le");
            let generated = read_input(
                &t,
                SampleInput::LexicalMeaningRequest {
                    meaning: Box::new(m),
                },
            );
            let sentence = generated["lexical"]["query"]["sentence"]["surface"]
                .as_str()
                .unwrap()
                .to_owned();
            let parsed = read_input(
                &t,
                SampleInput::SurfaceText {
                    text: sentence.clone(),
                },
            );
            assert_eq!(parsed["lexical"]["query"]["reading"]["kind"], "unique");
            commit(
                &t,
                "sample",
                FiniteCommand::Workspace {
                    sample_changes: vec![SampleChange::Add {
                        id: "sentence".into(),
                        input: SampleInput::SurfaceText { text: sentence },
                        annotation: "应用保存的句子".into(),
                        source: SourceBinding::BindToResult,
                    }],
                },
            );
            let persisted = t.store().load().unwrap();
            assert_eq!(persisted.project.samples()[0], raw_source);
            assert_eq!(
                open(&t)["authorityHash"],
                serde_json::to_value(&persisted.authority).unwrap()
            );
            let retry = submit(&t, &original);
            assert_eq!(retry["replayed"], true);
            assert_eq!(
                retry["authorityHash"],
                serde_json::to_value(&persisted.authority).unwrap()
            );
            assert_eq!(
                retry["lexical"]["catalog"]["senses"]
                    .as_array()
                    .unwrap()
                    .len(),
                17
            );
        }
    }
}

#[test]
fn productive_preview_remains_temporary_and_compounds_preserve_current_forms() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let t = Temp::new();
        root(&t, profile, false);
        enable(&t);
        let command = prepare(&t, "le", vec![Segment::L, Segment::E]);
        let head = sense_of(&command);
        commit(&t, "coin", command);
        let p = t.store().load().unwrap();
        let material = p.project.lexical_component().unwrap().noun(Noun::Stone);
        let expr = NominalExpr::MadeOf { head, material };
        let before = files(&t.0);
        let r = read(
            &t,
            json!({"kind":"previewFormation","expression":expr,"number":"Plural"}),
        );
        assert_eq!(r["lexical"]["formation"]["kind"], "form");
        assert_eq!(r["lexical"]["formation"]["form"]["plan"]["kind"], "lexical");
        assert!(
            r["lexical"]["formation"]["form"]["plan"]["words"][0]["origin"]["snapshot"].is_string()
        );
        assert_eq!(files(&t.0), before);
        let manual = r["manualMarkdown"].as_str().unwrap();
        assert!(manual.contains("临时构词预览"));
        assert!(!manual.contains("当前示例尚未接入正式语言项目"));
        assert!(manual.starts_with("# 已保存语言使用手册"));
    }
}

#[test]
fn samples_canon_and_polysemy_compare_actual_reading_without_fabricating_source_pronunciation() {
    let t = Temp::new();
    root(&t, ProfileId::AgglutinativeV1, false);
    enable(&t);
    let command = prepare(&t, "le", vec![Segment::L, Segment::E]);
    let sense = sense_of(&command);
    commit(&t, "coin", command);
    let m = meaning(&t, sense.clone());
    let p = t.store().load().unwrap();
    let text = p
        .project
        .lexical_component()
        .unwrap()
        .realize(&m)
        .unwrap()
        .surface();
    commit(
        &t,
        "sample",
        FiniteCommand::Workspace {
            sample_changes: vec![
                SampleChange::Add {
                    id: "typed".into(),
                    input: SampleInput::LexicalMeaningRequest {
                        meaning: Box::new(m),
                    },
                    annotation: "typed".into(),
                    source: SourceBinding::BindToResult,
                },
                SampleChange::Add {
                    id: "surface".into(),
                    input: SampleInput::SurfaceText { text },
                    annotation: "surface".into(),
                    source: SourceBinding::BindToResult,
                },
            ],
        },
    );
    let p = t.store().load().unwrap();
    commit(
        &t,
        "confirm",
        FiniteCommand::CanonConfirm {
            id: CanonId::parse("name-intent").unwrap(),
            sample_id: "name".into(),
            expected_source_hash: canon_source_hash(&p.project.samples()[0]),
            binding: CanonBinding::Sense { id: sense.clone() },
        },
    );
    let old = read(&t, json!({"kind":"inspectCanon"}));
    let source = old["lexical"]["samples"].clone();
    assert_eq!(
        old["lexical"]["canon"]["active"][0]["currentSource"]["evaluation"]["kind"],
        "gap"
    );
    assert!(old["lexical"]["canon"]["active"][0]["currentSource"]["sentence"].is_null());
    assert_eq!(
        old["lexical"]["canon"]["active"][0]["intent"]["value"]["kind"],
        "available"
    );
    let owner = serde_json::from_value::<LexemeRef>(catalogue_sense(&old, &sense)["owner"].clone())
        .unwrap();
    let draft = read(
        &t,
        json!({"kind":"prepareSense","stableKey":"second","owner":owner,"label":"第二义","definition":"不猜测中文释义","animate":true}),
    );
    let command: FiniteCommand =
        serde_json::from_value(draft["lexical"]["preparedCommand"].clone()).unwrap();
    let p = t.store().load().unwrap();
    let proposed = request(&p, "sense", command);
    let preview = read(
        &t,
        json!({"kind":"previewChange","request":proposed,"meaning":null}),
    );
    let rows = preview["lexical"]["impact"]["samples"].as_array().unwrap();
    assert_eq!(rows[1]["after"]["evaluation"]["kind"], "accepted");
    assert_eq!(rows[1]["after"]["reading"]["code"], "ambiguousSurface");
    assert_eq!(rows[2]["after"]["evaluation"]["code"], "ambiguousSurface");
    assert_eq!(rows[2]["changes"], json!(["analysis"]));
    submit(&t, &proposed);
    let now = read(&t, json!({"kind":"inspectCanon"}));
    for i in 0..3 {
        assert_eq!(now["lexical"]["samples"][i]["source"], source[i]["source"]);
    }
    assert_eq!(
        now["lexical"]["samples"][2]["currentView"]["evaluation"]["code"],
        "ambiguousSurface"
    );
}

#[test]
fn comparison_preserves_lca_and_missing_sense_gaps_and_current_canon_intent() {
    let t = Temp::new();
    root(&t, ProfileId::IsolatingSvoV1, false);
    let root_head = t.store().load().unwrap().project.head().clone();
    enable(&t);
    let command = prepare(&t, "le", vec![Segment::L, Segment::E]);
    let sense = sense_of(&command);
    commit(&t, "coin", command);
    let m = meaning(&t, sense.clone());
    let p = t.store().load().unwrap();
    commit(
        &t,
        "confirm",
        FiniteCommand::CanonConfirm {
            id: CanonId::parse("late").unwrap(),
            sample_id: "name".into(),
            expected_source_hash: canon_source_hash(&p.project.samples()[0]),
            binding: CanonBinding::Sense { id: sense.clone() },
        },
    );
    commit(
        &t,
        "fork",
        FiniteCommand::ForkBranch {
            branch_id: BranchId::parse("old").unwrap(),
            label: "旧支 ``` <script>".into(),
            source_branch: BranchId::main(),
            source_head: root_head.clone(),
        },
    );
    let r = read(
        &t,
        json!({"kind":"compareBranches","otherBranch":"main","meaning":m}),
    );
    let cmp = &r["lexical"]["comparison"];
    assert_eq!(
        cmp["ancestor"]["snapshot"]["historyHead"],
        serde_json::to_value(root_head).unwrap()
    );
    for key in ["ancestor", "current"] {
        assert_eq!(
            cmp[key]["sentence"]["evaluation"]["code"],
            "lexicalLayerNotEnabled"
        );
    }
    assert_eq!(cmp["other"]["sentence"]["evaluation"]["kind"], "accepted");
    assert_eq!(
        r["lexical"]["canon"]["active"][0]["intent"]["value"]["code"],
        "lexicalLayerNotEnabled"
    );
    let row = cmp["senses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["reference"] == serde_json::to_value(&sense).unwrap())
        .unwrap();
    assert_eq!(row["other"]["kind"], "available");
    assert_eq!(row["ancestor"]["kind"], "gap");
    commit(
        &t,
        "enable-old",
        language(LanguageAction::EnableLexicon {
            spec: LexicalContract::current(),
        }),
    );
    let r = read(&t, json!({"kind":"inspectCanon"}));
    assert_eq!(
        r["lexical"]["canon"]["active"][0]["intent"]["value"]["code"],
        "senseUnavailableAtHead"
    );
    assert_eq!(r["writeContext"]["lexicalEnabled"], true);
    assert_eq!(r["writeContext"]["hasCanonHistory"], true);
}

#[test]
fn full_form_collision_catalog_covers_number_slots_and_predicate_paradigms() {
    let t = Temp::new();
    root(&t, ProfileId::AgglutinativeV1, false);
    enable(&t);
    let c = prepare(&t, "la", vec![Segment::L, Segment::A]);
    let la = sense_of(&c);
    commit(&t, "la", c);
    commit(
        &t,
        "loss",
        language(LanguageAction::AppendSoundChanges {
            changes: vec![BuiltinChange::FinalFrontVowelLoss],
        }),
    );
    let c = prepare(&t, "lam", vec![Segment::L, Segment::A, Segment::M]);
    let lam = sense_of(&c);
    commit(&t, "lam", c);
    let p = t.store().load().unwrap();
    let base = p.project.bootstrap_language();
    let u = base
        .realize(&Meaning {
            subject: NounPhrase {
                noun: Noun::Person,
                number: Number::Singular,
            },
            predicate: Predicate::Sleep,
            object: None,
            polarity: Polarity::Positive,
            tense: Tense::Past,
            speech_act: SpeechAct::Statement,
        })
        .unwrap();
    let phones = u.words().last().unwrap().segments();
    let c = prepare(&t, "past-homophone", phones);
    let same = sense_of(&c);
    commit(&t, "homophone", c);
    let r = read(&t, json!({"kind":"catalog"}));
    assert!(catalogue_sense(&r, &lam)["singular"]["homophones"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["reference"] == serde_json::to_value(&la).unwrap() && v["number"] == "Plural"));
    assert!(catalogue_sense(&r, &same)["singular"]["homophones"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["kind"] == "predicate" && v["tense"] == "Past"));
    let pred = &r["lexical"]["catalog"]["predicates"][0];
    assert!(pred["past"]["homophones"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["reference"] == serde_json::to_value(&same).unwrap()));
    assert_eq!(
        pred["past"]["phonemic"],
        u.words()
            .last()
            .unwrap()
            .segments()
            .iter()
            .map(|s| s.symbol())
            .collect::<String>()
    );
}

#[test]
fn readonly_envelope_is_closed_scoped_authority_bound_and_never_creates_missing_projects() {
    let t = Temp::new();
    root(&t, ProfileId::AgglutinativeV1, false);
    enable(&t);
    let p = t.store().load().unwrap();
    let good = read_request(&t, &p, json!({"kind":"catalog"}));
    let baseline = files(&t.0);
    for invalid in [
        {
            let mut x = good.clone();
            x["action"]["extra"] = json!(true);
            x
        },
        {
            let mut x = good.clone();
            x["query"] = Value::Null;
            x
        },
        {
            let mut x = good.clone();
            x["languageId"] = json!("telysta:language:foreign");
            x
        },
        {
            let mut x = good.clone();
            x["expectedAuthority"] = json!("0".repeat(64));
            x
        },
        {
            let mut x = good.clone();
            x["action"] = json!({"kind":"evaluate","head":"f".repeat(64),"input":{"kind":"surfaceText","text":"a b"}});
            x
        },
    ] {
        assert!(invoke(invalid).is_err());
        assert_eq!(files(&t.0), baseline);
    }
    let duplicate = good.to_string().replacen(
        "{",
        "{\"schemaVersion\":\"telysta-finite-project-request.v5\",",
        1,
    );
    assert!(finite_project(&duplicate).is_err());
    let missing = Temp::new();
    let mut x = good;
    x["projectRoot"] = json!(missing.0);
    assert!(invoke(x).is_err());
    assert!(!missing.0.exists());
    // Workspace changes do not move head, but do invalidate the read authority.
    commit(
        &t,
        "workspace",
        FiniteCommand::Workspace {
            sample_changes: vec![SampleChange::Add {
                id: "later".into(),
                input: SampleInput::SurfaceText {
                    text: "later".into(),
                },
                annotation: "later".into(),
                source: SourceBinding::BindToResult,
            }],
        },
    );
    assert_eq!(
        invoke(read_request(&t, &p, json!({"kind":"catalog"})))
            .unwrap_err()
            .code,
        "stale_project"
    );
}

#[test]
fn no_hit_changes_do_not_fabricate_observable_changes_and_metadata_is_fenced() {
    let t = Temp::new();
    root(&t, ProfileId::AgglutinativeV1, false);
    enable(&t);
    let c = read(
        &t,
        json!({"kind":"prepareNoun","stableKey":"metadata","formation":{"kind":"root","phones":["L","E"],"animate":true},"label":"```\n# unsafe heading\n```","definition":"```` <script> [unsafe](javascript:x)"}),
    );
    let command: FiniteCommand =
        serde_json::from_value(c["lexical"]["preparedCommand"].clone()).unwrap();
    let sense = sense_of(&command);
    commit(&t, "coin", command);
    let p = t.store().load().unwrap();
    let proposed = request(
        &p,
        "same-mode",
        language(LanguageAction::SetSpelling {
            spelling: SpellingMode::Phonemic,
        }),
    );
    let r = read(
        &t,
        json!({"kind":"previewChange","request":proposed,"meaning":null}),
    );
    let impact = &r["lexical"]["impact"];
    assert_eq!(impact["changedSenses"], 0);
    assert_eq!(impact["changedPredicates"], 0);
    assert_eq!(impact["changedSamples"], 0);
    let manual = r["manualMarkdown"].as_str().unwrap();
    assert!(manual.contains("````\n```\n# unsafe heading"));
    assert!(manual.contains("`````\n```` <script>"));
    assert_eq!(
        catalogue_sense(&r, &sense)["label"],
        "```\n# unsafe heading\n```"
    );
}

#[test]
fn formation_peers_match_catalog_and_find_lexicalized_compounds_and_nominalizations() {
    let t = Temp::new();
    root(&t, ProfileId::AgglutinativeV1, false);
    enable(&t);
    let p = t.store().load().unwrap();
    let l = p.project.lexical_component().unwrap();
    let person = l.noun(Noun::Person);
    let stone = l.noun(Noun::Stone);
    let predicate = l.predicate(Predicate::Sleep);
    let extra = read(
        &t,
        json!({"kind":"prepareSense","stableKey":"alias","owner":l.noun_owner(Noun::Person),"label":"alias","definition":"author declaration","animate":true}),
    );
    commit(
        &t,
        "alias",
        serde_json::from_value(extra["lexical"]["preparedCommand"].clone()).unwrap(),
    );
    let c = read(&t, json!({"kind":"catalog"}));
    let f = read(
        &t,
        json!({"kind":"previewFormation","expression":{"kind":"sense","sense":person},"number":"Singular"}),
    );
    for field in ["homophones", "homographs"] {
        assert_eq!(
            f["lexical"]["formation"]["form"][field],
            catalogue_sense(&c, &person)["singular"][field]
        );
        assert!(!f["lexical"]["formation"]["form"][field]
            .as_array()
            .unwrap()
            .is_empty());
    }
    for (key, formation, expression) in [
        (
            "compound",
            Formation::MadeOf {
                head: person.clone(),
                material: stone.clone(),
            },
            NominalExpr::MadeOf {
                head: person,
                material: stone,
            },
        ),
        (
            "derived",
            Formation::SubjectParticipantOf {
                predicate: predicate.clone(),
            },
            NominalExpr::SubjectParticipantOf { predicate },
        ),
    ] {
        let draft = read(
            &t,
            json!({"kind":"prepareNoun","stableKey":key,"formation":formation,"label":key,"definition":"explicit formation"}),
        );
        let command: FiniteCommand =
            serde_json::from_value(draft["lexical"]["preparedCommand"].clone()).unwrap();
        let sense = sense_of(&command);
        commit(&t, key, command);
        let preview = read(
            &t,
            json!({"kind":"previewFormation","expression":expression,"number":"Singular"}),
        );
        assert!(preview["lexical"]["formation"]["form"]["homophones"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["reference"] == serde_json::to_value(&sense).unwrap()
                && p["number"] == "Singular"));
    }
}

#[test]
fn legacy_meaning_read_routes_keep_input_type_on_unactivated_history() {
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let t = Temp::new();
        root(&t, profile, false);
        let old_head = t.store().load().unwrap().project.head().clone();
        enable(&t);
        commit(
            &t,
            "fork",
            FiniteCommand::ForkBranch {
                branch_id: BranchId::parse("old").unwrap(),
                label: "old".into(),
                source_branch: BranchId::main(),
                source_head: old_head,
            },
        );
        let p = t.store().load().unwrap();
        let old = Meaning {
            subject: NounPhrase {
                noun: Noun::Person,
                number: Number::Singular,
            },
            predicate: Predicate::Sleep,
            object: None,
            polarity: Polarity::Positive,
            tense: Tense::Present,
            speech_act: SpeechAct::Statement,
        };
        let open=invoke(json!({"schemaVersion":REQUEST_SCHEMA,"action":{"kind":"open","projectRoot":t.0},"query":{"meaning":old,"analyzeText":null}})).unwrap();
        assert_eq!(open["lexical"]["query"]["evaluation"]["kind"], "accepted");
        let legacy=invoke(json!({"schemaVersion":"telysta-finite-project-request.v2","query":null,"action":{"kind":"compareBranches","projectRoot":t.0,"expectedAuthority":p.authority,"otherBranch":"main","meaning":old}})).unwrap();
        assert_eq!(
            legacy["lexical"]["comparison"]["input"]["kind"],
            "meaningRequest"
        );
        for side in ["ancestor", "current", "other"] {
            assert_eq!(
                legacy["lexical"]["comparison"][side]["sentence"]["evaluation"]["kind"],
                "accepted"
            );
        }
        let branch = p
            .project
            .branches()
            .into_iter()
            .find(|b| b.id() == &BranchId::main())
            .unwrap();
        let new = p
            .project
            .lexical_component_at(branch.head())
            .unwrap()
            .adapt_meaning(&old);
        let expanded = read(
            &t,
            json!({"kind":"compareBranches","otherBranch":"main","meaning":new}),
        );
        assert_eq!(
            expanded["lexical"]["comparison"]["current"]["sentence"]["evaluation"]["code"],
            "lexicalLayerNotEnabled"
        );
        let proposed = request(
            &p,
            "spelling",
            language(LanguageAction::SetSpelling {
                spelling: SpellingMode::Conservative,
            }),
        );
        let impact=invoke(json!({"schemaVersion":"telysta-finite-project-request.v3","query":null,"action":{"kind":"previewChange","projectRoot":t.0,"request":proposed,"meaning":old}})).unwrap();
        assert_eq!(
            impact["lexical"]["impact"]["witnessInput"]["kind"],
            "meaningRequest"
        );
        for side in ["sentenceBefore", "sentenceAfter"] {
            assert_eq!(
                impact["lexical"]["impact"][side]["evaluation"]["kind"],
                "accepted"
            );
        }
    }
}

#[test]
fn fresh_enabled_language_has_real_same_snapshot_exercises_and_unsaved_unknown_queries_keep_input()
{
    for profile in [ProfileId::AgglutinativeV1, ProfileId::IsolatingSvoV1] {
        let t = Temp::new();
        root(&t, profile, false);
        enable(&t);
        let before = files(&t.0);
        let r = open(&t);
        let manual = r["manualMarkdown"].as_str().unwrap();
        for label in [
            "### 练习 1",
            "### 练习 4",
            "答案（结构化意义）",
            "实际独立读法",
        ] {
            assert!(manual.contains(label), "{label}");
        }
        assert!(!manual.contains("当前示例尚未接入正式语言项目"));
        let text = "未决 ``` <script> αβγ";
        let input = SampleInput::SurfaceText { text: text.into() };
        let query = read_input(&t, input.clone());
        assert_eq!(
            query["lexical"]["query"]["input"],
            serde_json::to_value(input).unwrap()
        );
        assert_eq!(query["lexical"]["query"]["evaluation"]["kind"], "gap");
        assert!(query["lexical"]["query"]["sentence"].is_null());
        let manual = query["manualMarkdown"].as_str().unwrap();
        assert!(manual.contains("临时查询与独立分析"));
        assert!(manual.contains(text));
        assert_eq!(query["samples"].as_array().unwrap().len(), 1);
        assert_eq!(files(&t.0), before);
    }
}
