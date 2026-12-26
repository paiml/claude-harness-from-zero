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

/// A star stands for any text.
fn fits(pattern: &str, text: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == text,
        Some((start, rest)) => text.strip_prefix(start).is_some_and(|text| {
            (0..=text.len()).any(|n| text.get(n..).is_some_and(|t| fits(rest, t)))
        }),
    }
}

/// Does this rule speak about this shell command? `Bash(ls *)` also speaks about `ls` alone, and `Bash` about all.
fn catches(rule: &str, command: &str) -> bool {
    let rule = plain(rule);
    let inside = rule.strip_prefix("Bash(").and_then(|r| r.strip_suffix(')'));
    let inside = inside.unwrap_or(if rule == "Bash" { "*" } else { "" });
    fits(inside, command) || inside.strip_suffix(" *") == Some(command)
}

/// Does this rule stop changes in tests/fixtures, and only near them? One slash in front is the project, two are the whole disk.
fn protects(rule: &str) -> bool {
    let inside = rule.strip_prefix("Edit(").and_then(|r| r.strip_suffix(')'));
    let path = inside.unwrap_or("");
    let path = path.strip_prefix("./").unwrap_or(path);
    let path = path.strip_prefix('/').unwrap_or(path);
    let path = path.strip_prefix("**/").unwrap_or(path);
    let covers =
        |file: &str| fits(path, file) || fits(&format!("{}/*", path.trim_end_matches('/')), file);
    covers("tests/fixtures/two-tasks.json") && !covers("src/lib.rs")
}

#[test]
fn step_1_the_draft_has_three_lists() {
    for list in ["allow", "ask", "deny"] {
        assert!(!rules(list).is_empty(), "the list {list} is empty");
    }
}

#[test]
fn step_2_tests_run_without_a_question_and_nothing_wider() {
    let draft = draft();
    let more = |part: &Value, known: &[&str]| -> Vec<String> {
        let all = part.as_object().into_iter().flatten();
        let more = all.filter(|(name, _)| !known.contains(&name.as_str()));
        more.map(|(name, value)| format!("{name}: {value}"))
            .collect()
    };
    let known = [
        "allow",
        "ask",
        "deny",
        "disableBypassPermissionsMode",
        "disableAutoMode",
    ];
    let mut beside = more(&draft["permissions"], &known);
    beside.retain(|b| b != "defaultMode: \"default\"");
    beside.extend(more(&draft, &["permissions", "$schema"]));
    assert!(
        beside.is_empty(),
        "beside the three lists stands {beside:?}. It can let more run without a question. Take it out"
    );
    let allow = rules("allow");
    let covers =
        |r: &String| ["Bash(cargo test *)", "Bash(cargo test)"].contains(&plain(r).as_str());
    assert!(
        allow.iter().any(covers),
        "no allow rule for cargo test: {allow:?}"
    );
    let wide: Vec<_> = allow.iter().filter(|r| !covers(r)).collect();
    assert!(wide.is_empty(), "too wide: {wide:?}. Only cargo test may run without a question. Take the rest out of allow");
    // Claude Code looks at deny first, then at ask, then at allow.
    for list in ["deny", "ask"] {
        let stops: Vec<_> = rules(list)
            .into_iter()
            .filter(|r| catches(r, "cargo test"))
            .collect();
        assert!(
            stops.is_empty(),
            "cargo test does not run without a question, because of {list}: {stops:?}"
        );
    }
}

#[test]
fn step_3_a_push_asks_first() {
    let ask = rules("ask");
    let deny = rules("deny");
    for push in ["git push", "git push origin main"] {
        assert!(
            ask.iter().any(|r| catches(r, push)),
            "{push} does not ask: {ask:?}"
        );
        assert!(
            !deny.iter().any(|r| catches(r, push)),
            "{push} is blocked and never asks, because of deny: {deny:?}"
        );
    }
}

#[test]
fn step_4_the_fixtures_are_protected_by_a_rule_that_works() {
    let deny = rules("deny");
    assert!(
        deny.iter().any(|r| protects(r)),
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
        .replace(":*)", " *)")
        .replace("\\*", "*");
    let mut all: Vec<String> = vec![];
    for list in ["allow", "ask", "deny"] {
        all.extend(rules(list).iter().map(|r| plain(r)));
    }
    // Where a rule stands in a line. `Bash` is not named by `Bash(git push *)`.
    let place = |line: &str, rule: &str| {
        let mut found = line.match_indices(rule).map(|(at, _)| at);
        found.find(|at| !line[at + rule.len()..].starts_with('('))
    };
    // A line belongs to the rule that it names first. A line without a rule belongs to the one above it.
    let mut reasons: Vec<(&String, String)> = vec![];
    for line in why.lines() {
        let named = all.iter().filter_map(|r| Some((place(line, r)?, r))).min();
        match (named, reasons.last_mut()) {
            (Some((_, rule)), _) => reasons.push((rule, line.replace(rule.as_str(), " "))),
            (None, Some((_, reason))) => *reason += &format!(" {line}"),
            (None, None) => {}
        }
    }
    for rule in &all {
        let mut own = reasons.iter().filter(|(r, _)| *r == rule).peekable();
        assert!(own.peek().is_some(), "draft/WHY.md has no line for {rule}");
        let words = |text: &str| {
            let words = text.split_whitespace();
            words.filter(|w| w.chars().any(char::is_alphabetic)).count()
        };
        assert!(
            own.any(|(_, reason)| words(reason) >= 3),
            "draft/WHY.md gives no reason for {rule}"
        );
    }
}
