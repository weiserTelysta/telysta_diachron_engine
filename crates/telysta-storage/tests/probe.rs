mod support;
use rusqlite::Connection;
use std::fs;
use support::Sandbox;
use telysta_core::diagnostic::DiagnosticCode;
use telysta_storage::{schema::probe_sqlite_user_version_readonly, ProjectStore};

fn reject_unchanged(d: &Sandbox, expected: DiagnosticCode) {
    let files = d.files();
    let error = ProjectStore::open(d.0.join("source"))
        .err()
        .expect("must refuse");
    assert_eq!(error.code, expected);
    assert!(
        files == d.files(),
        "source bytes or directory entries changed"
    );
}

#[test]
fn probe_unreadable_wal_and_hot_journal() {
    for ext in ["-wal", "-journal"] {
        let d = Sandbox::new();
        let path = d.0.join("source");
        ProjectStore::create(&path, "test", "en")
            .unwrap()
            .close()
            .unwrap();
        fs::remove_file(d.0.join("source.lock")).unwrap();
        let extra = d.0.join(format!("source{ext}"));
        fs::create_dir(&extra).unwrap();
        assert!(probe_sqlite_user_version_readonly(&path).is_err());
        reject_unchanged(&d, DiagnosticCode::StorageIoError);
        fs::remove_dir(&extra).unwrap();
        fs::write(extra, [0x41; 1024]).unwrap();
        reject_unchanged(&d, DiagnosticCode::StorageIoError);
    }
}

#[test]
fn refuse_foreign_and_incomplete_databases_without_creating_lock() {
    for id in [0, 1234] {
        let d = Sandbox::new();
        let path = d.0.join("source");
        let c = Connection::open(&path).unwrap();
        c.execute_batch("CREATE TABLE other(data); PRAGMA user_version=3;")
            .unwrap();
        c.pragma_update(None, "application_id", id).unwrap();
        drop(c);
        reject_unchanged(&d, DiagnosticCode::InvalidInput);
    }
    let d = Sandbox::new();
    let path = d.0.join("source");
    ProjectStore::create(&path, "test", "en")
        .unwrap()
        .close()
        .unwrap();
    fs::remove_file(d.0.join("source.lock")).unwrap();
    Connection::open(&path)
        .unwrap()
        .execute_batch("ALTER TABLE senses DROP COLUMN semantic_note;")
        .unwrap();
    reject_unchanged(&d, DiagnosticCode::InvalidInput);
}

#[test]
fn probe_committed_page1_version_and_application_id() {
    let src = Sandbox::new();
    let db = src.0.join("test");
    ProjectStore::create(&db, "test", "en")
        .unwrap()
        .close()
        .unwrap();
    let c = Connection::open(&db).unwrap();
    c.execute_batch(
        "PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; PRAGMA wal_checkpoint(TRUNCATE);",
    )
    .unwrap();
    for v in [3, 4, 99] {
        c.execute_batch(&format!("BEGIN; PRAGMA application_id=123; PRAGMA user_version={v}; UPDATE project_meta SET name='v{v}'; COMMIT;")).unwrap();
        let isolated = Sandbox::new();
        fs::copy(&db, isolated.0.join("source")).unwrap();
        let wal = fs::read(src.0.join("test-wal")).unwrap();
        let size = u32::from_be_bytes(wal[8..12].try_into().unwrap()) as usize;
        let tail = &wal[wal.len() - 2 * (size + 24)..];
        assert_eq!(
            &tail[0..8],
            &[0, 0, 0, 1, 0, 0, 0, 0],
            "page one precedes the commit"
        );
        assert_ne!(&tail[size + 28..size + 32], &[0; 4]);
        let log = isolated.0.join("source-wal");
        fs::write(&log, &wal).unwrap();
        reject_unchanged(
            &isolated,
            if v == 3 {
                DiagnosticCode::InvalidInput
            } else {
                DiagnosticCode::UnknownNewerFormat
            },
        );
        if v == 3 {
            fs::write(&log, &wal[..wal.len() - size - 24]).unwrap();
            assert_eq!(
                probe_sqlite_user_version_readonly(&isolated.0.join("source")).unwrap(),
                3
            );
            let mut bad = wal.clone();
            *bad.last_mut().unwrap() ^= 1;
            fs::write(&log, bad).unwrap();
            reject_unchanged(&isolated, DiagnosticCode::StorageIoError);
            let mut reset = wal.clone();
            reset.extend_from_slice(&wal[32..]);
            reset[wal.len() + 8] ^= 1;
            fs::write(&log, reset).unwrap();
            reject_unchanged(&isolated, DiagnosticCode::InvalidInput);
        }
    }
}

#[test]
fn legitimate_uncheckpointed_user_data_reopens_but_partial_frame_does_not() {
    let d = Sandbox::new();
    let src = d.0.join("live");
    ProjectStore::create(&src, "Old", "en")
        .unwrap()
        .close()
        .unwrap();
    let c = Connection::open(&src).unwrap();
    c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; PRAGMA wal_checkpoint(TRUNCATE); UPDATE project_meta SET name='From WAL';").unwrap();
    let copy = Sandbox::new();
    let isolated = copy.0.join("source");
    fs::copy(&src, &isolated).unwrap();
    let bytes = fs::read(d.0.join("live-wal")).unwrap();
    let log = copy.0.join("source-wal");
    fs::write(&log, &bytes[..bytes.len() - 1]).unwrap();
    reject_unchanged(&copy, DiagnosticCode::StorageIoError);
    fs::write(&log, &bytes).unwrap();
    let stored = ProjectStore::open(isolated).unwrap();
    assert_eq!(stored.snapshot().unwrap().name, "From WAL");
}

#[cfg(unix)]
#[test]
fn reject_ambiguous_identity_before_sqlite_opens() {
    let d = Sandbox::new();
    let path = d.0.join("source");
    ProjectStore::create(&path, "Original", "en")
        .unwrap()
        .close()
        .unwrap();
    fs::remove_file(d.0.join("source.lock")).unwrap();
    let alias = d.0.join("alias");
    fs::hard_link(&path, &alias).unwrap();
    reject_unchanged(&d, DiagnosticCode::StorageIoError);
    fs::remove_file(alias).unwrap();
    std::os::unix::fs::symlink(&path, d.0.join("source-shm")).unwrap();
    reject_unchanged(&d, DiagnosticCode::StorageIoError);
}
