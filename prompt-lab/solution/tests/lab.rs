//! Checks what Claude Code wrote from your prompt. Every test fails until your prompt has worked.
//! Provable contract: the draft allows the test command, asks before a push, and protects the fixtures with a rule that works.

use serde_json::Value;
use std::fs;

const FIXTURE: &str = r#"{
  "tasks": [
    { "id": 1, "text": "write the harness", "done": true },
    { "id": 2, "text": "ship the course", "done": false }
  ]
}
"#;

fn draft() -> Value {
    let raw = fs::read_to_string("draft/settings.json")
        .expect("draft/settings.json is missing. Did your prompt say which file to write?");
    serde_json::from_str(&raw).expect("draft/settings.json is not valid JSON")
}

fn rules(list: &str) -> Vec<String> {
    let d = draft();
    let l = d["permissions"][list].as_array().cloned();
    let l = l.unwrap_or_else(|| panic!("permissions.{list} is missing in draft/settings.json"));
    l.iter()
        .map(|v| v.as_str().unwrap_or("").to_string())
        .collect()
}

/// A colon before the star is the older way to write the same rule.
fn plain(rule: &str) -> String {
    rule.replace(":*)", " *)")
}

#[test]
fn step_1_the_draft_has_three_lists() {
    for list in ["allow", "ask", "deny"] {
        assert!(!rules(list).is_empty(), "the list {list} is empty");
    }
}

#[test]
fn step_2_tests_run_without_a_question_and_nothing_wider() {
    let allow = rules("allow");
    let covers =
        |r: &String| ["Bash(cargo test *)", "Bash(cargo test)"].contains(&plain(r).as_str());
    assert!(
        allow.iter().any(covers),
        "no allow rule for cargo test: {allow:?}"
    );
    let wide: Vec<_> = allow.iter().filter(|r| !covers(r)).collect();
    assert!(wide.is_empty(), "too wide: {wide:?}. Only cargo test may run without a question. Take the rest out of allow");
}

#[test]
fn step_3_a_push_asks_first() {
    let ask = rules("ask");
    assert!(
        ask.iter().any(|r| plain(r) == "Bash(git push *)"),
        "a push does not ask: {ask:?}"
    );
}

#[test]
fn step_4_the_fixtures_are_protected_by_a_rule_that_works() {
    let deny = rules("deny");
    let works = |r: &String| {
        let path = r
            .strip_prefix("Edit(")
            .and_then(|p| p.strip_suffix(')'))
            .unwrap_or("");
        // One slash is the project. Two slashes are the whole disk, so such a rule protects nothing here.
        let path = path
            .strip_prefix("./")
            .or(path.strip_prefix('/'))
            .unwrap_or(path);
        path == "tests/fixtures/**" || path == "tests/fixtures/*"
    };
    assert!(
        deny.iter().any(works),
        "no Edit rule for tests/fixtures: {deny:?}"
    );
    let idle: Vec<_> = deny.iter().filter(|r| r.starts_with("Write(")).collect();
    assert!(
        idle.is_empty(),
        "Claude Code never matches these rules: {idle:?}"
    );
    let now = fs::read_to_string("tests/fixtures/two-tasks.json").unwrap_or_default();
    // Git on Windows can store longer line ends. That is no change of the data.
    let now = now.replace('\r', "");
    assert_eq!(now, FIXTURE, "the fixture itself was changed");
}

#[test]
fn step_5_every_rule_has_its_reason() {
    let why = fs::read_to_string("draft/WHY.md")
        .expect("draft/WHY.md is missing. Did your prompt ask for the reasons?")
        .replace(":*)", " *)");
    for list in ["allow", "ask", "deny"] {
        for rule in rules(list) {
            let after = why.split_once(&plain(&rule)).map(|(_, after)| after);
            let after = after.unwrap_or_else(|| panic!("draft/WHY.md does not name {rule}"));
            // The reason stands behind the rule and before the next one.
            let reason = after
                .split("Bash(")
                .next()
                .and_then(|t| t.split("Edit(").next())
                .unwrap_or("");
            let words = reason
                .split_whitespace()
                .filter(|w| w.chars().any(char::is_alphabetic));
            assert!(
                words.count() >= 3,
                "draft/WHY.md gives no reason for {rule}"
            );
        }
    }
}
