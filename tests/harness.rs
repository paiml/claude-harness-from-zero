//! Tests for the harness itself: the settings file must say what the course says it says.

use serde_json::Value;
use tasks::Store;

fn settings() -> Value {
    let raw = std::fs::read_to_string(".claude/settings.json").unwrap();
    serde_json::from_str(&raw).unwrap()
}

fn rules(kind: &str) -> Vec<String> {
    settings()["permissions"][kind]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn builds_and_tests_are_allowed() {
    let allow = rules("allow");
    assert!(allow.contains(&"Bash(cargo build:*)".to_string()));
    assert!(allow.contains(&"Bash(cargo test:*)".to_string()));
}

#[test]
fn pushing_asks_first() {
    assert!(rules("ask").contains(&"Bash(git push:*)".to_string()));
}

#[test]
fn rm_rf_and_fixture_edits_are_denied() {
    let deny = rules("deny");
    assert!(deny.contains(&"Bash(rm -rf:*)".to_string()));
    assert!(deny.contains(&"Edit(tests/fixtures/**)".to_string()));
    // "`Write(path)`, `Glob(path)`, and `Grep(path)` rules don't match": https://code.claude.com/docs/en/permissions
    assert!(!deny.iter().any(|r| r.starts_with("Write(")));
}

#[test]
fn the_protected_fixture_still_loads() {
    let store = Store::load(std::path::Path::new("tests/fixtures/two-tasks.json")).unwrap();
    assert_eq!(store.tasks.len(), 2);
    assert!(store.tasks[0].done);
}
