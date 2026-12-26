//! Checks what Claude Code wrote from your prompt. Every test fails until your prompt has worked.
//! Provable contract: the draft allows the test command, asks before a push, and protects the fixtures.
//! It knows only the forms of the rules below. It says nothing about any other rule, it only refuses it.

use serde_json::Value;
use std::fs;

const FIXTURE: &str = r#"{
  "tasks": [
    { "id": 1, "text": "write the harness", "done": true },
    { "id": 2, "text": "ship the course", "done": false }
  ]
}
"#;

/// The forms that this check knows. Another rule can be right too, but this check cannot tell.
const ALLOW: [&str; 2] = ["Bash(cargo test *)", "Bash(cargo test)"];
const ASK: [&str; 2] = ["Bash(git push *)", "Bash(git push*)"];
const DENY: [&str; 4] = [
    "Edit(tests/fixtures/**)",
    "Edit(/tests/fixtures/**)",
    "Edit(tests/**)",
    "Edit(**/fixtures/**)",
];
/// This one may stand in deny beside the rule for the fixtures.
const FORCE: &str = "Bash(git push --force *)";

fn draft() -> Value {
    let raw = fs::read_to_string("draft/settings.json")
        .expect("draft/settings.json is missing. Did your prompt say which file to write?");
    serde_json::from_str(&raw).expect("draft/settings.json is not valid JSON")
}

fn rules(list: &str) -> Vec<String> {
    let d = draft();
    let l = d["permissions"][list].as_array().cloned();
    let l = l.unwrap_or_else(|| panic!("permissions.{list} is missing in draft/settings.json"));
    let text = |v: &Value| {
        let text = v.as_str().filter(|text| !text.trim().is_empty());
        text.unwrap_or_else(|| panic!("{list} holds {v}. Each rule is a text in quotes"))
            .to_string()
    };
    l.iter().map(text).collect()
}

/// A colon before the star is the older way to write the same rule.
fn plain(text: &str) -> String {
    text.replace(":*)", " *)")
}

/// The list holds one of the rules in `known`, and nothing but them and `extra`.
fn only_known(list: &str, known: &[&str], extra: &[&str]) {
    let rules: Vec<String> = rules(list).iter().map(|r| plain(r)).collect();
    let is = |r: &String, forms: &[&str]| forms.contains(&r.as_str());
    assert!(
        rules.iter().any(|r| is(r, known)),
        "{list} holds {rules:?}. This check knows only these forms: {known:?}"
    );
    let other = rules.iter().filter(|r| !is(r, known) && !is(r, extra));
    let other: Vec<_> = other.collect();
    assert!(
        other.is_empty(),
        "{list} also holds {other:?}. This check knows only these forms: {known:?} {extra:?}"
    );
}

#[test]
fn step_1_the_draft_has_three_lists() {
    for list in ["allow", "ask", "deny"] {
        assert!(!rules(list).is_empty(), "the list {list} is empty");
    }
}

#[test]
fn step_2_tests_run_without_a_question_and_nothing_else() {
    only_known("allow", &ALLOW, &[]);
    let draft = draft();
    let names = |part: &Value| -> Vec<String> {
        let part = part.as_object().into_iter().flatten();
        part.map(|(name, _)| name.clone()).collect()
    };
    let mut other = names(&draft["permissions"]);
    other.retain(|n| !["allow", "ask", "deny", "defaultMode"].contains(&n.as_str()));
    other.extend(names(&draft).into_iter().filter(|n| n != "permissions"));
    assert!(
        other.is_empty(),
        "This check knows only these keys: permissions with allow, ask, deny and defaultMode. Take out {other:?}"
    );
    let mode = draft["permissions"].get("defaultMode");
    let mode = mode.map_or("\"default\"".to_string(), Value::to_string);
    assert!(
        ["\"default\"", "\"manual\""].contains(&mode.as_str()),
        "defaultMode is {mode}. This check knows only \"default\" and \"manual\", which is the same mode"
    );
}

#[test]
fn step_3_a_push_asks_first() {
    only_known("ask", &ASK, &[]);
}

#[test]
fn step_4_the_fixtures_are_protected() {
    only_known("deny", &DENY, &[FORCE]);
    let now = fs::read_to_string("tests/fixtures/two-tasks.json").unwrap_or_default();
    // Git on Windows can store longer line ends. That is no change of the data.
    let now = now.replace('\r', "");
    assert_eq!(now, FIXTURE, "the fixture itself was changed");
}

#[test]
fn step_5_every_rule_has_its_reason() {
    let why = fs::read_to_string("draft/WHY.md")
        .expect("draft/WHY.md is missing. Did your prompt ask for the reasons?");
    let why = plain(&why.replace("\\*", "*"));
    let all: Vec<String> = ["allow", "ask", "deny"]
        .iter()
        .flat_map(|list| rules(list))
        .map(|r| plain(&r))
        .collect();
    let lines: Vec<&str> = why.lines().collect();
    let indent = |line: &str| line.len() - line.trim_start().len();
    // The names of the rules are no words of a reason.
    let words = |line: &str| {
        let line = all.iter().fold(line.to_string(), |l, r| l.replace(r, " "));
        let words = line.split_whitespace();
        words.filter(|w| w.chars().any(char::is_alphabetic)).count()
    };
    for rule in &all {
        let named = (0..lines.len()).filter(|n| lines[*n].contains(rule.as_str()));
        // The reason stands on the line that names the rule, or on lines under it that are indented more.
        let reason = named.map(|n| {
            let more = |l: &&&str| l.trim().is_empty() || indent(l) > indent(lines[n]);
            let under = lines[n + 1..].iter().take_while(more);
            words(lines[n]) + under.map(|l| words(l)).sum::<usize>()
        });
        let most = reason.max();
        assert!(most.is_some(), "draft/WHY.md does not name {rule}");
        assert!(
            most >= Some(3),
            "draft/WHY.md has fewer than three words for {rule}. Write them on the line of the rule, or indented under it"
        );
    }
}
