//! One test per falsification test in contracts/task-store-v1.yaml.
//! scripts/receipt.sh checks that every FALSIFY-TS-nnn id has a test named falsify_ts_nnn here.

use tasks::{run, Error, Store};

fn filled(n: u32) -> Store {
    let mut s = Store::default();
    for i in 1..=n {
        s.add(&format!("task {i}")).unwrap();
    }
    s
}

#[test]
fn falsify_ts_001_ids_are_unique_and_increase() {
    let s = filled(10);
    let ids: Vec<u32> = s.tasks.iter().map(|t| t.id).collect();
    assert_eq!(ids, (1..=10).collect::<Vec<u32>>());
}

#[test]
fn falsify_ts_002_blank_text_is_rejected() {
    let mut s = filled(2);
    let before = s.tasks.clone();
    assert_eq!(s.add("   "), Err(Error::EmptyText));
    assert_eq!(s.tasks, before);
}

#[test]
fn falsify_ts_003_unknown_id_is_rejected() {
    let mut s = filled(2);
    let before = s.tasks.clone();
    assert_eq!(s.done(99), Err(Error::NotFound(99)));
    assert_eq!(s.tasks, before);
}

#[test]
fn falsify_ts_004_done_is_idempotent() {
    let mut once = filled(3);
    once.done(2).unwrap();
    let mut twice = filled(3);
    twice.done(2).unwrap();
    twice.done(2).unwrap();
    assert_eq!(once, twice);
    assert!(once.tasks[1].done && !once.tasks[0].done && !once.tasks[2].done);
}

#[test]
fn falsify_ts_005_list_order_is_insertion_order() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.json");
    for word in ["first", "second", "third"] {
        run(&["add".into(), word.into()], &path, &mut Vec::new()).unwrap();
    }
    let mut out = Vec::new();
    run(&["list".into()], &path, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let words: Vec<&str> = text
        .lines()
        .map(|l| l.rsplit(' ').next().unwrap())
        .collect();
    assert_eq!(words, ["first", "second", "third"]);
}

#[test]
fn falsify_ts_006_save_then_load_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.json");
    let mut s = filled(4);
    s.done(3).unwrap();
    s.save(&path).unwrap();
    assert_eq!(Store::load(&path).unwrap(), s);
    // a missing file loads as the empty store
    let missing = dir.path().join("absent.json");
    assert_eq!(Store::load(&missing).unwrap(), Store::default());
}
