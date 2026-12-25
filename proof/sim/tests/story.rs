//! The scene shows only what the manifest holds, and nothing when the numbers do not agree.

use harness_sim::motion::HOLDS;
use harness_sim::story::{Story, PRE, STOP};
use serde_json::{json, Value};

fn step(run: &str, printed: &str) -> Value {
    json!({"says": "It says. (`x`)", "runs": [{"run": run, "printed": printed, "ms": 4.0}]})
}

fn manifest() -> Value {
    json!({"commit": "abc", "measured_at": "today", "demos": [{"id": "sim-checkpoint", "result": "PASS", "steps": [
        step("ls try.sh", "try.sh\n"),
        step("sh try.sh 'cargo test'", "exit=0\n"),
        step("sh try.sh 'rm -rf target'", "BLOCKED\nhere\nexit=2\n"),
        step("sh stop.sh false", "BLOCKED too\nexit=2\n"),
        step("sh stop.sh true", "exit=0\n"),
        step("cat .claude/refusals.log", "one\ntwo\n"),
        step("sh scripts/measure.sh", "refusals=2\npretooluse=1\nstop=1\ncommits=9\n"),
    ]}]})
}

#[test]
fn the_story_is_what_the_demo_printed() {
    let story = Story::read(&manifest().to_string()).unwrap();
    let events = story.events.iter();
    let seen = events.map(|e| (e.hook, &e.text[..], e.exit, &e.answer[..]));
    let expected = [
        (PRE, "cargo test", 0, ""),
        (PRE, "rm -rf target", 2, "BLOCKED here"),
        (STOP, "I am done", 2, "BLOCKED too"),
        (STOP, "I am done", 0, ""),
    ];
    assert_eq!(seen.collect::<Vec<_>>(), expected);
    let second = &story.events[1];
    assert_eq!((&second.says[..], second.ms), ("It says.", 4.0));
    assert_eq!(story.log, ["one", "two"]);
    assert_eq!(story.counts[3], ("commits".to_string(), 9));
    assert_eq!(story.from, "commit abc, today");
}

#[test]
fn a_story_that_is_not_complete_is_refused() {
    let runs = |n: usize| format!("/demos/0/steps/{n}/runs/0/printed");
    let (agree, ends) = ("do not agree", "not end with exit=0 or exit=2");
    let zeros = "refusals=0\npretooluse=0\nstop=0\n";
    let nothing = json!([step("sh scripts/measure.sh", zeros)]);
    let twice = "refusals=2\npretooluse=1\nstop=1\nrefusals=5\n";
    for (place, value, why) in [
        ("/demos/0/result".into(), json!("FAIL"), "is FAIL"),
        ("/demos/0/steps".into(), nothing, agree),
        (runs(1), json!("exit=2\n"), agree),
        (runs(2), json!("exit=0\n"), agree),
        (runs(2), json!("exit=2\nBLOCKED\n"), ends),
        (runs(2), json!("exit=1\n"), ends),
        (runs(5), json!("one\n"), agree),
        (runs(6), json!("refusals=3\npretooluse=1\nstop=1\n"), agree),
        (runs(6), json!("refusals=2\npretooluse=2\nstop=1\n"), agree),
        (runs(6), json!("refusals=2\npretooluse=1\nstop=2\n"), agree),
        (runs(6), json!("refusals=2\n"), agree),
        (runs(6), json!(twice), agree),
    ] {
        let mut manifest = manifest();
        *manifest.pointer_mut(&place).expect("a place") = value.clone();
        let said = Story::read(&manifest.to_string()).unwrap_err();
        assert!(said.contains(why), "{place} = {value}: {said}");
    }
}

#[test]
fn the_tray_holds_all_refused_commands() {
    let filled = |n: usize| {
        let mut manifest = manifest();
        let steps = manifest["demos"][0]["steps"].as_array_mut().unwrap();
        let refused = steps[2].clone();
        steps.splice(2..3, vec![refused; n]);
        let counts = format!("refusals={}\npretooluse={n}\nstop=1\n", n + 1);
        steps[n + 4]["runs"][0]["printed"] = "one\n".repeat(n + 1).into();
        steps[n + 5]["runs"][0]["printed"] = counts.into();
        Story::read(&manifest.to_string())
    };
    assert_eq!(filled(HOLDS - 1).unwrap().log.len(), HOLDS);
    assert!(filled(HOLDS).unwrap_err().contains("the tray holds 6"));
}
