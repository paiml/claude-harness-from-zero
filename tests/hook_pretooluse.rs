//! The PreToolUse hook must refuse a banned command, and only a banned command.

use std::io::Write;
use std::process::{Command, Stdio};

/// Run the hook with `input` on stdin; return (exit code, stderr, refusal log).
fn run_hook(input: &str) -> (i32, String, String) {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("refusals.log");
    let mut child = Command::new("sh")
        .arg(".claude/hooks/pretooluse-ban.sh")
        .env("CLAUDE_REFUSAL_LOG", &log)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let logged = std::fs::read_to_string(&log).unwrap_or_default();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stderr).unwrap(),
        logged,
    )
}

fn bash_call(command: &str) -> String {
    format!(r#"{{"tool_name":"Bash","tool_input":{{"command":"{command}"}}}}"#)
}

#[test]
fn a_force_push_is_refused_with_exit_2() {
    let (code, stderr, log) = run_hook(&bash_call("git push --force origin main"));
    assert_eq!(code, 2);
    assert!(stderr.contains("BLOCKED"));
    assert!(stderr.contains("git push --force"));
    assert!(log.contains("pretooluse"));
}

#[test]
fn every_banned_fragment_is_refused() {
    let list = std::fs::read_to_string(".claude/hooks/banned.txt").unwrap();
    let banned: Vec<&str> = list
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    assert!(banned.len() >= 5);
    for fragment in banned {
        let (code, _, _) = run_hook(&bash_call(&format!("echo hi {fragment} x")));
        assert_eq!(code, 2, "{fragment} was not refused");
    }
}

#[test]
fn an_ordinary_command_passes_and_logs_nothing() {
    let (code, stderr, log) = run_hook(&bash_call("cargo test"));
    assert_eq!(code, 0);
    assert!(stderr.is_empty());
    assert!(log.is_empty());
}

#[test]
fn the_hook_is_wired_into_settings() {
    let raw = std::fs::read_to_string(".claude/settings.json").unwrap();
    let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let entry = &v["hooks"]["PreToolUse"][0];
    assert_eq!(entry["matcher"], "Bash");
    let cmd = entry["hooks"][0]["command"].as_str().unwrap();
    assert!(cmd.ends_with("pretooluse-ban.sh"));
}
