//! One test per falsification test in the contracts of this repo.
//! scripts/receipt.sh checks that every FALSIFY-XX-nnn id has a test named falsify_xx_nnn here.

use serde_json::json;
use std::{fs, path::Path, process::Command};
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

// contracts/pre-tool-use-v1.yaml: the rules, for the real hook and for copies with one planted fault.

const HOOK: &str = ".claude/hooks/pretooluse-ban.sh";
const LIST: &str = ".claude/hooks/banned.txt";
const BANNED: [&str; 7] = [
    "git push --force",
    "git push -f",
    "git reset --hard",
    "--no-verify",
    "rm -rf",
    "| sh",
    "| bash",
];

/// Give a tool call to the hook in the project copy `dir`, as Claude Code does.
/// Returns the exit code, the message, and the new lines of the log.
fn hook(dir: &Path, command: &str, description: &str) -> (Option<i32>, String, String) {
    let log = dir.join(".claude/refusals.log");
    let _ = fs::remove_file(&log);
    let input = json!({"tool_input": {"command": command, "description": description}});
    fs::write(dir.join("call.json"), input.to_string()).unwrap();
    let mut shell = Command::new("sh");
    shell.args(["-c", &format!("{HOOK} < call.json 2>&1")]);
    shell.env_remove("CLAUDE_REFUSAL_LOG").current_dir(dir);
    let out = shell.output().unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    let logged = fs::read_to_string(&log).unwrap_or_default();
    (out.status.code(), said, logged)
}

/// Is each banned fragment refused, named and logged, wherever it stands in the call?
fn refuses_what_is_banned(dir: &Path) -> bool {
    BANNED.iter().all(|banned| {
        let calls = [(*banned, ""), ("git status", *banned)];
        calls.iter().all(|(command, description)| {
            let (code, said, logged) = hook(dir, command, description);
            let named = said.contains(&format!("\"{banned}\" is banned"));
            let end = format!("\tpretooluse\t{banned}\n");
            code == Some(2) && named && logged.ends_with(&end) && logged.lines().count() == 1
        })
    })
}

/// Does each ordinary call pass, without a word and without a log line?
fn lets_the_rest_pass(dir: &Path) -> bool {
    let calls = ["cargo test", "git status", "git push", "cargo fmt --all"];
    let passes = |call| hook(dir, call, "an ordinary call") == (Some(0), "".into(), "".into());
    calls.into_iter().all(passes)
}

/// The rule holds for a copy of the real hook, and it breaks with each fault: (file, text, new text).
fn holds_and_finds(rule: fn(&Path) -> bool, faults: &[(&str, &str, &str)]) {
    let copy = tempfile::tempdir().unwrap();
    let mut cp = Command::new("cp");
    cp.args(["-Rp", ".claude"]).arg(copy.path());
    assert!(cp.status().unwrap().success());
    assert!(rule(copy.path()), "the real hook breaks the rule");
    for (file, from, to) in faults {
        let path = copy.path().join(file);
        let real = fs::read_to_string(&path).unwrap();
        assert!(real.contains(from), "{file} does not hold {from:?}");
        fs::write(&path, real.replace(from, to)).unwrap();
        assert!(!rule(copy.path()), "{file}: {to:?} was not found");
        println!("fault refused: {file}: {from:?} -> {to:?}");
        fs::write(&path, real).unwrap();
    }
}

#[test]
fn falsify_pt_001_a_banned_call_is_refused_and_logged() {
    let faults = [
        (HOOK, "exit 2", "exit 1"),
        (HOOK, ">> \"$log\"", "> /dev/null"),
        (HOOK, "is banned here", "is fine"),
        (HOOK, "input=$(cat)", "input=$(sed 's/description.*//')"),
        (HOOK, "*\"$banned\"*", "*\" $banned\"*"),
        (HOOK, "#!/bin/sh", "#!/bin/no-such-shell"),
        (LIST, "rm -rf\n", ""),
        (LIST, "| bash", "#| bash"),
    ];
    holds_and_finds(refuses_what_is_banned, &faults);
}

#[test]
fn falsify_pt_002_an_ordinary_call_passes() {
    let faults = [
        (LIST, "git push -f", "git push"),
        (HOOK, "\nexit 0", "\nexit 2"),
    ];
    holds_and_finds(lets_the_rest_pass, &faults);
}
