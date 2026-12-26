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
    l.iter().map(|v| v.as_str().unwrap_or("").replace(":*)", " *)")).collect()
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
    let covers = |r: &String| r == "Bash(cargo test *)" || r == "Bash(cargo test)";
    assert!(allow.iter().any(covers), "no allow rule for cargo test: {allow:?}");
    for wide in ["Bash", "Bash(*)", "Bash(cargo *)", "Bash(cargo*)", "Bash(git *)"] {
        assert!(!allow.iter().any(|r| r == wide), "{wide} allows far more than you need");
    }
}

#[test]
fn step_3_a_push_asks_first() {
    let ask = rules("ask");
    assert!(ask.iter().any(|r| r == "Bash(git push *)"), "a push does not ask: {ask:?}");
}

#[test]
fn step_4_the_fixtures_are_protected_by_a_rule_that_works() {
    let deny = rules("deny");
    let works = |r: &String| {
        let path = r.strip_prefix("Edit(").and_then(|p| p.strip_suffix(')')).unwrap_or("");
        let path = path.trim_start_matches("./").trim_start_matches('/');
        path == "tests/fixtures/**" || path == "tests/fixtures/*"
    };
    assert!(deny.iter().any(works), "no Edit rule for tests/fixtures: {deny:?}");
    let idle: Vec<_> = deny.iter().filter(|r| r.starts_with("Write(")).collect();
    assert!(idle.is_empty(), "Claude Code never matches these rules: {idle:?}");
    let now = fs::read_to_string("tests/fixtures/two-tasks.json").unwrap_or_default();
    assert_eq!(now, FIXTURE, "the fixture itself was changed");
}

#[test]
fn step_5_every_rule_has_its_reason() {
    let why = fs::read_to_string("draft/WHY.md")
        .expect("draft/WHY.md is missing. Did your prompt ask for the reasons?")
        .replace(":*)", " *)");
    for list in ["allow", "ask", "deny"] {
        for rule in rules(list) {
            assert!(why.contains(&rule), "draft/WHY.md does not explain {rule}");
        }
    }
}
