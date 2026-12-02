//! The Stop hook must refuse "done" while the tests are red.

use std::process::{Command, Stdio};

/// Run the Stop hook with `test_cmd` as the test command; return (exit code, stderr, log).
fn run_hook(test_cmd: &str) -> (i32, String, String) {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("refusals.log");
    let out = Command::new("sh")
        .arg(".claude/hooks/stop-tests-green.sh")
        .env("CLAUDE_REFUSAL_LOG", &log)
        .env("STOP_TEST_CMD", test_cmd)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let logged = std::fs::read_to_string(&log).unwrap_or_default();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stderr).unwrap(),
        logged,
    )
}

#[test]
fn red_tests_refuse_done() {
    let (code, stderr, log) = run_hook("false");
    assert_eq!(code, 2);
    assert!(stderr.contains("not green"));
    assert!(log.contains("\tstop\t"));
}

#[test]
fn green_tests_allow_done() {
    let (code, stderr, log) = run_hook("true");
    assert_eq!(code, 0);
    assert!(stderr.is_empty());
    assert!(log.is_empty());
}

#[test]
fn the_stop_hook_is_wired_into_settings() {
    let raw = std::fs::read_to_string(".claude/settings.json").unwrap();
    let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let cmd = v["hooks"]["Stop"][0]["hooks"][0]["command"]
        .as_str()
        .unwrap();
    assert!(cmd.ends_with("stop-tests-green.sh"));
}
