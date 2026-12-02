//! The lab check must be able to fail. Each wrong answer below is one a learner
//! could hand in; `lab/check.sh` must refuse every one and accept the real answer.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const REGISTERED: &str = r#"{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[
  {"type":"command","command":"\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/pretooluse-ban.sh"}]}]}}"#;

/// Build a starter directory with `hook` (None = no hook file) and `settings`.
fn starter(root: &Path, hook: Option<&str>, settings: &str) {
    let hooks = root.join(".claude/hooks");
    fs::create_dir_all(&hooks).unwrap();
    fs::copy(
        "lab/starter/.claude/hooks/banned.txt",
        hooks.join("banned.txt"),
    )
    .unwrap();
    fs::write(root.join(".claude/settings.json"), settings).unwrap();
    if let Some(body) = hook {
        let path = hooks.join("pretooluse-ban.sh");
        fs::write(&path, body).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// Run the lab check against a starter built from `hook` and `settings`.
fn check(hook: Option<&str>, settings: &str) -> (bool, String) {
    let dir = tempfile::tempdir().unwrap();
    starter(dir.path(), hook, settings);
    let out = Command::new("sh")
        .arg("lab/check.sh")
        .env("LAB_STARTER", dir.path())
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    (out.status.success(), text)
}

fn reference_hook() -> String {
    fs::read_to_string(".claude/hooks/pretooluse-ban.sh").unwrap()
}

#[test]
fn the_reference_answer_passes() {
    let (ok, text) = check(Some(&reference_hook()), REGISTERED);
    assert!(ok, "{text}");
    assert!(text.contains("LAB OK"), "{text}");
}

#[test]
fn the_starter_as_shipped_fails() {
    let settings = fs::read_to_string("lab/starter/.claude/settings.json").unwrap();
    let (ok, text) = check(None, &settings);
    assert!(!ok);
    assert!(text.contains("no executable hook"), "{text}");
}

#[test]
fn a_hook_that_is_not_registered_fails_even_if_the_word_appears() {
    let settings = r#"{"note":"PreToolUse goes here","hooks":{"Stop":[]}}"#;
    let (ok, text) = check(Some(&reference_hook()), settings);
    assert!(!ok);
    assert!(text.contains("does not register"), "{text}");
}

#[test]
fn a_hook_registered_for_another_tool_fails() {
    let settings = REGISTERED.replace("\"Bash\"", "\"Edit\"");
    let (ok, text) = check(Some(&reference_hook()), &settings);
    assert!(!ok);
    assert!(text.contains("does not register"), "{text}");
}

#[test]
fn a_hook_that_allows_everything_fails() {
    let (ok, text) = check(Some("#!/bin/sh\ncat >/dev/null\nexit 0\n"), REGISTERED);
    assert!(!ok);
    assert!(text.contains("did not refuse"), "{text}");
}

#[test]
fn a_hook_that_blocks_everything_fails() {
    let (ok, text) = check(Some("#!/bin/sh\ncat >/dev/null\nexit 2\n"), REGISTERED);
    assert!(!ok);
    assert!(text.contains("refused an ordinary command"), "{text}");
}

#[test]
fn a_hook_that_hard_codes_the_answer_fails() {
    let hook = "#!/bin/sh\ncase $(cat) in *'git push --force'*) exit 2 ;; esac\nexit 0\n";
    let (ok, text) = check(Some(hook), REGISTERED);
    assert!(!ok);
    assert!(text.contains("does not read banned.txt"), "{text}");
}

#[test]
fn the_check_leaves_the_real_refusal_log_alone() {
    let before = fs::read_to_string(".claude/refusals.log").unwrap_or_default();
    let (ok, text) = check(Some(&reference_hook()), REGISTERED);
    assert!(ok, "{text}");
    assert_eq!(
        fs::read_to_string(".claude/refusals.log").unwrap_or_default(),
        before
    );
}
