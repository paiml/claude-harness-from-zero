//! One test per falsification test in the contracts of this repo.
//! scripts/receipt.sh checks that every FALSIFY-XX-nnn id has a test named falsify_xx_nnn here.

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

// contracts/harness-hooks-v1.yaml: the rules, for the real hooks and for copies with one planted fault.

const BANNED: &str = "git push --force,git push -f,git reset --hard,--no-verify,rm -rf,| sh,| bash";

/// Run a line of the shell in the harness copy `dir`, where `cargo` is always red. Returns exit code and output.
fn shell(dir: &Path, line: &str) -> (Option<i32>, String) {
    let mut shell = Command::new("sh");
    shell.args(["-c", &format!("PATH=$PWD/red:$PATH; {line} 2>&1")]);
    for name in ["CLAUDE_REFUSAL_LOG", "REFUSAL_LOG", "STOP_TEST_CMD"] {
        shell.env_remove(name);
    }
    let out = shell.current_dir(dir).output().unwrap();
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

/// The rules of the contract that the harness copy in `dir` breaks.
fn broken_rules(dir: &Path) -> Vec<&'static str> {
    let log = dir.join(".claude/refusals.log");
    let new_lines = || {
        let lines = fs::read_to_string(&log).unwrap_or_default();
        let _ = fs::remove_file(&log);
        lines
    };
    new_lines();
    let one = |lines: &str, end: &str| lines.lines().count() == 1 && lines.ends_with(end);
    let tool = |command: &str| {
        let input = format!(r#"{{"tool_input":{{"command":"{command}"}}}}"#);
        shell(dir, &format!("echo '{input}' | {PRE}"))
    };
    let refused = BANNED.split(',').all(|banned| {
        let (code, said) = tool(&format!("x {banned} y"));
        let logged = one(&new_lines(), &format!("\tpretooluse\t{banned}\n"));
        code == Some(2) && said.contains(&format!("\"{banned}\" is banned")) && logged
    });
    let ordinary = ["cargo test", "git status", "git push", "cargo fmt --all"];
    let passes = |c: &&str| tool(c) == (Some(0), String::new()) && new_lines().is_empty();
    let ordinary = ordinary.iter().all(passes);
    let (code, said) = shell(dir, &format!("{STOP} < /dev/null"));
    let check = "cargo test --quiet && sh scripts/receipt.sh";
    let logged = one(&new_lines(), &format!("\tstop\t{check}\n"));
    let red = code == Some(2) && said.contains(&format!("\"{check}\" is not green")) && logged;
    let green = shell(dir, &format!("STOP_TEST_CMD=true {STOP} < /dev/null"))
        == (Some(0), String::new())
        && new_lines().is_empty();
    BANNED.split(',').for_each(|banned| drop(tool(banned)));
    shell(dir, &format!("{STOP} < /dev/null"));
    let (_, counts) = shell(dir, &format!("sh {MEASURE}"));
    let counted = counts.starts_with("refusals=8\npretooluse=7\nstop=1\n");
    let rules = [
        (refused, "banned"),
        (ordinary, "ordinary"),
        (red && green, "done"),
        (counted, "counted"),
    ];
    let broken = rules.iter().filter(|(kept, _)| !kept);
    broken.map(|(_, rule)| *rule).collect()
}

/// Copy the harness, plant each fault (file, text, new text), and see that `rule` is broken.
fn faults_break(rule: &str, faults: &[(&str, &str, &str)]) {
    let copy = tempfile::tempdir().unwrap();
    let make = "git clone -qn . \"$0\" && cp -Rp .claude scripts \"$0\" &&
        mkdir \"$0/red\" && printf '#!/bin/sh\\nexit 1\\n' > \"$0/red/cargo\" && chmod +x \"$0/red/cargo\"";
    let mut shell = Command::new("sh");
    shell.args(["-c", make]).arg(copy.path());
    assert!(shell.status().unwrap().success());
    assert_eq!(broken_rules(copy.path()), [""; 0], "the real harness");
    for (file, from, to) in faults {
        let path = copy.path().join(file);
        let real = fs::read_to_string(&path).unwrap();
        assert!(real.contains(from), "{file} does not hold {from:?}");
        fs::write(&path, real.replace(from, to)).unwrap();
        let found = broken_rules(copy.path()).contains(&rule);
        assert!(found, "{file}: {to:?} was not found");
        println!("fault refused: {file}: {from:?} -> {to:?}");
        fs::write(&path, real).unwrap();
    }
}

const PRE: &str = ".claude/hooks/pretooluse-ban.sh";
const STOP: &str = ".claude/hooks/stop-tests-green.sh";
const LIST: &str = ".claude/hooks/banned.txt";
const MEASURE: &str = "scripts/measure.sh";

#[test]
fn falsify_hh_001_a_banned_command_is_refused_and_logged() {
    let faults = [
        (PRE, "exit 2", "exit 1"),
        (PRE, ">> \"$log\"", "> /dev/null"),
        (PRE, "is banned here", "is fine"),
        (LIST, "rm -rf\n", ""),
        (LIST, "| bash", "#| bash"),
    ];
    faults_break("banned", &faults);
}

#[test]
fn falsify_hh_002_an_ordinary_command_passes() {
    let faults = [
        (LIST, "git push -f", "git push"),
        (PRE, "\nexit 0", "\nexit 2"),
    ];
    faults_break("ordinary", &faults);
}

#[test]
fn falsify_hh_003_no_done_while_the_check_is_red() {
    let faults = [
        (STOP, "exit 2", "exit 0"),
        (STOP, "exit 0", "exit 2"),
        (STOP, "cargo test --quiet &&", "true ||"),
        (STOP, ">> \"$log\"", "> /dev/null"),
    ];
    faults_break("done", &faults);
}

#[test]
fn falsify_hh_004_each_refusal_is_counted_once() {
    let faults = [
        (MEASURE, "pre + stop", "pre + pre"),
        (MEASURE, "== stage", "!= stage"),
    ];
    faults_break("counted", &faults);
}
