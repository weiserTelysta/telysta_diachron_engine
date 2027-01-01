mod common;
use common::temp_dir;
use telysta_app::{AppSession, CommitRequest, Mutation};
use telysta_core::id::{LexemeId, OperationId, SenseId};

#[test]
fn forge_rechecks_spelling_and_concept_without_breaking_replay_or_manual_homographs() {
    let mut s = AppSession::default();
    s.create_project(temp_dir("root_conflict").join("seed.telysta"), "test", "en")
        .unwrap();
    let snap = s.auto_seed_core_lexicon(42, 1, 1, 2).unwrap();
    let make_req = |spelling: &str, gloss: Option<&str>| {
        let mut lex = snap.lexemes[0].clone();
        let mut sense = snap.senses[0].clone();
        lex.citation_spelling = spelling.into();
        lex.id = LexemeId::generate();
        sense.lexeme_id = lex.id.clone();
        sense.id = SenseId::generate();
        if let Some(g) = gloss {
            sense.glosses.clear();
            sense.glosses.insert("en".into(), g.into());
        }
        CommitRequest {
            operation_id: OperationId::generate(),
            expected_revision: snap.current_revision.clone(),
            summary: "adopt root".into(),
            mutations: vec![Mutation::UpsertLexeme(lex), Mutation::UpsertSense(sense)],
        }
    };
    let mut duplicate = make_req(
        &snap.lexemes[0].citation_spelling.to_uppercase(),
        Some("sunrise"),
    );
    let covered = make_req("new_word", None);
    assert!(s.commit_forge_root(duplicate.clone()).is_err());
    assert!(s.commit_forge_root(covered).is_err());
    assert_eq!(s.snapshot().unwrap(), snap);
    let valid = make_req("new_word", Some("sunset"));
    let rev = s.commit_forge_root(valid.clone()).unwrap().revision_id;
    let replay = s.commit_forge_root(valid).unwrap();
    assert!(replay.replayed);
    assert_eq!(replay.revision_id, rev);
    duplicate.expected_revision = rev;
    s.commit(duplicate).unwrap();
    assert_eq!(s.snapshot().unwrap().lexemes.len(), 3);
}
