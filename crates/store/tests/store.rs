#![allow(clippy::unwrap_used)]

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use vertex_store::{ActivityCheck, ActivityQuery, Chunk, Store, StoreError};

#[test]
fn equal_configurations_are_stored_once() {
    let s = Store::in_memory().unwrap();
    let one = "<config>".repeat(5000);
    let (a, known) = s.add_snapshot("fw", one.as_bytes(), "manual").unwrap();
    assert!(!known && a.size == 40_000);
    let (b, known) = s.add_snapshot("fw", one.as_bytes(), "scheduled").unwrap();
    assert!(known && b.id == a.id && b.seen_at >= a.seen_at);
    let (c, known) = s.add_snapshot("fw", b"changed", "manual").unwrap();
    assert!(!known && c.id != a.id);
    // Back to the first state: a new point in time, but no new contents.
    let (d, known) = s.add_snapshot("fw", one.as_bytes(), "manual").unwrap();
    assert!(!known && d.id != a.id && d.hash == a.hash);
    assert_eq!(s.snapshot_contents(d.id).unwrap(), one.as_bytes());
    assert_eq!(s.snapshots(Some("fw")).unwrap().iter().map(|x| x.id).collect::<Vec<_>>(), [d.id, c.id, a.id]);

    s.describe_snapshot(a.id, "before the migration", true).unwrap();
    assert_eq!(s.clear_snapshots(i64::MAX, 1).unwrap(), 1);
    let left = s.snapshots(None).unwrap();
    assert_eq!(left.iter().map(|x| x.id).collect::<Vec<_>>(), [d.id, a.id]);
    assert!(matches!(s.snapshot_contents(c.id), Err(StoreError::Missing(_))));
}

#[test]
fn the_activity_log_shows_edits() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("vertex.db");
    let s = Store::open(&path, [7; 32]).unwrap();
    for i in 0..5 {
        s.record("admin", "config.commit", "fw-1", &format!("change {i}"), "ok").unwrap();
    }
    assert_eq!(s.check_activity().unwrap().broken_at, None);
    let found = s.activity(&ActivityQuery { text: "CHANGE 3".into(), ..Default::default() }).unwrap();
    assert_eq!((found.len(), found[0].id), (1, 4));
    let older = s.activity(&ActivityQuery { before: Some(3), limit: 10, ..Default::default() }).unwrap();
    assert_eq!(older.iter().map(|a| a.id).collect::<Vec<_>>(), [2, 1]);

    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute("UPDATE activity SET detail = 'nothing' WHERE id = 3", []).unwrap();
    assert_eq!(s.check_activity().unwrap().broken_at, Some(3));
    raw.execute("DELETE FROM activity WHERE id <= 3", []).unwrap();
    assert_eq!(s.check_activity().unwrap().broken_at, Some(4));
    // Without the signing key the chain cannot be made to fit again.
    drop(s);
    let other = Store::open(&path, [8; 32]).unwrap();
    assert!(other.check_activity().unwrap().broken_at.is_some());
}

#[test]
fn a_log_from_another_computer_is_taken_over() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.db");
    let s = Store::open(&path, [7; 32]).unwrap();
    for i in 0..4 {
        s.record("me", "test", &format!("{i}"), "", "ok").unwrap();
    }
    assert_eq!(s.sign_activity_again().unwrap(), 0, "it is its own already");
    drop(s);

    let other = Store::open(&path, [8; 32]).unwrap();
    assert_eq!(other.sign_activity_again().unwrap(), 4);
    other.record("me", "test", "4", "", "ok").unwrap();
    assert_eq!(other.check_activity().unwrap(), ActivityCheck { entries: 5, broken_at: None });
    // An edited log of one's own is not made to look right.
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute("UPDATE activity SET target = '9' WHERE id = 3", []).unwrap();
    assert_eq!(other.sign_activity_again().unwrap(), 0);
    assert_eq!(other.check_activity().unwrap().broken_at, Some(3));
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Case {
    title: String,
}

#[test]
fn documents_are_kept_and_found() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("deep/vertex.db");
    let s = Store::open(&path, [0; 32]).unwrap();
    let one = Case { title: "Slow payroll".into() };
    s.put_searchable("case", "1", &one, &one.title, "10.20.30.40 dropped by Block-Hostile").unwrap();
    s.put_searchable("case", "2", &Case { title: "Other".into() }, "Other", "tunnel to branch").unwrap();
    s.put("setting", "theme", &"dark").unwrap();
    assert_eq!(s.get::<Case>("case", "1").unwrap().unwrap(), one);
    assert_eq!(s.get::<String>("setting", "theme").unwrap().as_deref(), Some("dark"));
    assert_eq!(s.all::<Case>("case").unwrap().len(), 2);
    for query in ["payroll", "10.20.30.40", "block-ho", "slow dropped", "10.20"] {
        let hits = s.search(query, 10).unwrap();
        assert_eq!(hits.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(), ["1"], "{query}");
    }
    assert!(s.search("\" OR *", 10).unwrap().is_empty());
    assert!(s.search("  ", 10).unwrap().is_empty());
    assert!(s.remove("case", "1").unwrap() && !s.remove("case", "1").unwrap());
    // Everything of one source, whose identifier may look like a pattern.
    for id in ["c_%", "c_%|a", "c_%/7", "c_%/7|a", "c_%7", "cxy|a", "c"] {
        s.put_searchable("score", id, &id, "Score", "ninety").unwrap();
    }
    assert_eq!(s.all_of::<String>("score", "c_%").unwrap(), ["c_%", "c_%/7", "c_%/7|a", "c_%|a"]);
    assert!(s.all_of::<String>("case", "c_%").unwrap().is_empty());
    assert_eq!((s.remove_of("case", "c_%").unwrap(), s.remove_of("score", "c_%").unwrap()), (0, 4));
    let mut left = s.all::<String>("score").unwrap();
    left.sort();
    assert_eq!(left, ["c", "c_%7", "cxy|a"]);
    assert_eq!(s.search("ninety", 10).unwrap().len(), 3);
    assert!(s.search("payroll", 10).unwrap().is_empty());

    let copy = folder.path().join("copy.db");
    s.back_up(&copy).unwrap();
    assert!(s.back_up(&copy).is_err());
    assert_eq!(Store::open(&copy, [0; 32]).unwrap().all::<Case>("case").unwrap().len(), 1);
}

#[test]
fn series_pieces_come_back_in_order() {
    let s = Store::in_memory().unwrap();
    let piece = |first: i64, last: i64| Chunk { first, last, points: 3, data: vec![first as u8] };
    let (a, b, c) = (piece(10, 19), piece(20, 29), piece(30, 39));
    s.add_series("fw", [("cpu", &c), ("cpu", &a), ("cpu", &b), ("memory", &a)]).unwrap();
    assert_eq!(s.series("fw", "cpu", 15, 30).unwrap(), [a, b.clone(), c]);
    assert_eq!(s.series("fw", "cpu", 21, 25).unwrap(), std::slice::from_ref(&b));
    let longer = Chunk { last: 25, points: 9, ..b };
    s.add_series("fw", [("cpu", &longer)]).unwrap();
    assert_eq!(s.series("fw", "cpu", 21, 25).unwrap(), [longer]);
    assert_eq!(s.metrics("fw").unwrap(), ["cpu", "memory"]);
    assert_eq!(s.clear_series(20).unwrap(), 2);
}

#[test]
fn refuses_what_it_does_not_understand() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("vertex.db");
    rusqlite::Connection::open(&path).unwrap().pragma_update(None, "user_version", 99).unwrap();
    assert!(matches!(Store::open(&path, [0; 32]), Err(StoreError::TooNew)));
    let path = folder.path().join("noise.db");
    std::fs::write(&path, "this is not a database, but it is long enough to look at".repeat(100)).unwrap();
    assert!(Store::open(&path, [0; 32]).is_err());
}

#[test]
fn a_damaged_database_is_noticed_when_it_is_opened() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("vertex.db");
    let s = Store::open(&path, [0; 32]).unwrap();
    for i in 0..400 {
        s.record("admin", "config.commit", "fw-1", &format!("change {i} {}", "x".repeat(200)), "ok").unwrap();
    }
    s.settle().unwrap();
    drop(s);
    assert!(Store::open(&path, [0; 32]).unwrap().prove().is_ok());
    // The first pages stay as they are, so that it still looks like a database.
    let mut data = std::fs::read(&path).unwrap();
    let from = data.len() / 2;
    data[from..from + 8192].fill(0x5a);
    std::fs::write(&path, data).unwrap();
    assert!(matches!(Store::open(&path, [0; 32]), Err(StoreError::Damaged(_) | StoreError::Database(_))));
}

#[test]
fn after_closing_one_file_holds_everything() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("vertex.db");
    let s = Store::open(&path, [7; 32]).unwrap();
    s.record("admin", "config.commit", "fw-1", "the last change", "ok").unwrap();
    s.settle().unwrap();
    // The first one is still open, as it is when a program just ends.
    let copy = folder.path().join("copy.db");
    std::fs::copy(&path, &copy).unwrap();
    let copy = Store::open(&copy, [7; 32]).unwrap();
    assert_eq!(copy.activity(&ActivityQuery::default()).unwrap()[0].detail, "the last change");
    assert_eq!(s.activity(&ActivityQuery::default()).unwrap().len(), 1);
}

#[test]
fn removing_a_lot_lets_others_in_and_gives_space_back() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("vertex.db");
    let s = Store::open(&path, [0; 32]).unwrap();
    // Contents that cannot be packed.
    let noise = |n: u8| {
        let mut data = vec![0; 1 << 20];
        blake3::Hasher::new().update(&[n]).finalize_xof().fill(&mut data);
        data
    };
    for n in 0..30 {
        s.add_snapshot("fw", &noise(n), "commit").unwrap();
    }
    let kept = s.add_snapshot("other", &noise(99), "commit").unwrap().0;
    let pieces: Vec<Chunk> =
        (0..1200).map(|n| Chunk { first: n, last: n, points: 1, data: vec![1; 100] }).collect();
    s.add_series("fw", pieces.iter().map(|c| ("cpu", c))).unwrap();
    s.add_series("other", [("cpu", &pieces[0])]).unwrap();
    s.settle().unwrap();
    assert!(s.size().unwrap() > 30 << 20);

    let (removing, answered) = (AtomicBool::new(true), AtomicU32::new(0));
    std::thread::scope(|t| {
        t.spawn(|| {
            while removing.load(Ordering::Relaxed) {
                assert_eq!(s.snapshots(Some("other")).unwrap().len(), 1);
                answered.fetch_add(1, Ordering::Relaxed);
            }
        });
        s.remove_snapshots_of("fw").unwrap();
        s.remove_series_of("fw").unwrap();
        s.shrink().unwrap();
        removing.store(false, Ordering::Relaxed);
    });
    assert!(answered.into_inner() > 5);

    assert_eq!(s.snapshots(None).unwrap().len(), 1);
    assert_eq!(s.snapshot_contents(kept.id).unwrap(), noise(99));
    assert!(s.metrics("fw").unwrap().is_empty() && s.metrics("other").unwrap().len() == 1);
    s.settle().unwrap();
    s.prove().unwrap();
    assert!(std::fs::metadata(&path).unwrap().len() < 2 << 20);
}
