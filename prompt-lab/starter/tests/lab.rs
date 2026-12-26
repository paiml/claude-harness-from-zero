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
    l.iter()
        .map(|v| v.as_str().unwrap_or("").to_string())
        .collect()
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
    assert!(
        mode.is_none_or(|m| m == "default" || m == "manual"),
        "defaultMode is {mode:?}. This check knows only \"default\" and \"manual\", which is the same mode"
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
    // The reason stands behind the name of the rule or under it. It ends at the next rule. Words of a heading do not count.
    let mut named: Vec<(&String, usize)> = vec![];
    for line in why.lines() {
        let mut at = 0;
        loop {
            let rest = &line[at..];
            let next = all.iter().filter_map(|r| Some((rest.find(r.as_str())?, r)));
            let next = next.min();
            let text = &rest[..next.map_or(rest.len(), |(start, _)| start)];
            let words = text.split_whitespace();
            let words = words.filter(|w| w.chars().any(char::is_alphabetic)).count();
            if let (Some((_, count)), false) =
                (named.last_mut(), line.trim_start().starts_with('#'))
            {
                *count += words;
            }
            let Some((start, rule)) = next else { break };
            named.push((rule, 0));
            at += start + rule.len();
        }
    }
    for rule in &all {
        let words = named.iter().filter(|(r, _)| *r == rule).map(|(_, n)| *n);
        let words = words.max();
        assert!(words.is_some(), "draft/WHY.md does not name {rule}");
        assert!(
            words >= Some(3),
            "draft/WHY.md has fewer than three words behind or under {rule}"
        );
    }
}
