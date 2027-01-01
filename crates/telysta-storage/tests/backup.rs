mod support;
use std::fs;
use std::sync::{Arc, Barrier};
use support::Sandbox;
use telysta_core::id::EditionId;
use telysta_storage::ProjectStore;

#[test]
fn backup_does_not_replace_the_live_database_or_existing_files() {
    let d = Sandbox::new();
    let live = d.0.join("live.telysta");
    let s = ProjectStore::create(&live, "Live", "en").unwrap();
    let prior = d.0.join("prior.telysta");
    fs::write(&prior, b"first backup").unwrap();
    fs::write(d.0.join("prior.telysta.tmp"), b"unfinished work").unwrap();
    let files = d.files();
    assert!(s.export_standalone_backup(prior).is_err());
    assert!(s.export_standalone_backup(live).is_err());
    assert!(files == d.files());
}

#[test]
fn backup_avoids_sidecars_and_unrelated_temporary_files() {
    let d = Sandbox::new();
    let s = ProjectStore::create(d.0.join("live"), "Live", "en").unwrap();
    let dest = d.0.join("new.telysta");
    for ext in ["-wal", "-shm", "-journal", ".lock"] {
        let name = d.0.join(format!("new.telysta{ext}"));
        fs::write(&name, b"recovery").unwrap();
        let files = d.files();
        assert!(s.export_standalone_backup(&dest).is_err());
        assert!(files == d.files());
        fs::remove_file(&name).unwrap();
        assert!(s.export_standalone_backup(name).is_err());
    }
    let tmp = d.0.join("new.telysta.tmp");
    fs::write(&tmp, b"mine").unwrap();
    s.export_standalone_backup(&dest).unwrap();
    assert_eq!(fs::read(tmp).unwrap(), b"mine");
    assert!(!d.files().keys().any(|k| k.starts_with(".telysta-stage-")));
}

#[test]
fn concurrent_backup_has_one_winner_and_is_portable_with_frozen_folio() {
    let d = Sandbox::new();
    let dest = d.0.join("书稿's backup.telysta");
    let barrier = Arc::new(Barrier::new(2));
    let mut threads = vec![];
    for name in ["A", "B"] {
        let source = d.0.join(name);
        let dest = dest.clone();
        let barrier = barrier.clone();
        threads.push(std::thread::spawn(move || {
            let mut s = ProjectStore::create(source, name, "en").unwrap();
            let e = s.publish_edition(EditionId::generate(), "E1").unwrap();
            barrier.wait();
            s.export_standalone_backup(dest).ok().map(|sum| (sum, e))
        }));
    }
    let winners: Vec<_> = threads
        .into_iter()
        .filter_map(|h| h.join().unwrap())
        .collect();
    assert_eq!(winners.len(), 1);
    let (summary, edition) = winners.into_iter().next().unwrap();
    let other = Sandbox::new();
    let restored = other.0.join("restored");
    fs::rename(&dest, &restored).unwrap();
    let s = ProjectStore::open(restored).unwrap();
    assert_eq!(s.summary().unwrap(), summary);
    assert_eq!(s.snapshot().unwrap().editions, [edition]);
    assert!(!d.files().keys().any(|k| k.starts_with(".telysta-stage-")));
}
