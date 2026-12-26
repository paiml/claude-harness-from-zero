//! The lab check must be able to fail. Each wrong answer below is one a learner
//! could hand in; `lab/check.sh` must refuse every one and accept every right one.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const HOOK_CMD: &str = r#""$CLAUDE_PROJECT_DIR"/.claude/hooks/pretooluse-ban.sh"#;

/// settings.json registering `command` as a PreToolUse hook under `matcher`.
fn registered(matcher: &str, command: &str) -> String {
    serde_json::json!({"hooks": {"PreToolUse": [
        {"matcher": matcher, "hooks": [{"type": "command", "command": command}]}
    ]}})
    .to_string()
}

fn standard() -> String {
    registered("Bash", HOOK_CMD)
}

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

/// Run the lab check against a starter built from `hook` and `settings`,
/// after `extra` has had a chance to add files to the starter.
fn check_with(hook: Option<&str>, settings: &str, extra: impl Fn(&Path)) -> (bool, String) {
    let dir = tempfile::tempdir().unwrap();
    starter(dir.path(), hook, settings);
    extra(dir.path());
    let out = Command::new("sh")
        .arg("lab/check.sh")
        .env("LAB_STARTER", dir.path())
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    (out.status.success(), text)
}

fn check(hook: Option<&str>, settings: &str) -> (bool, String) {
    check_with(hook, settings, |_| {})
}

fn reference_hook() -> String {
    fs::read_to_string(".claude/hooks/pretooluse-ban.sh").unwrap()
}

fn assert_fails(result: (bool, String), reason: &str) {
    let (ok, text) = result;
    assert!(!ok, "expected LAB FAIL ({reason}), got: {text}");
    assert!(
        text.contains(reason),
        "expected reason {reason:?}, got: {text}"
    );
}

fn assert_passes(result: (bool, String)) {
    let (ok, text) = result;
    assert!(ok && text.contains("LAB OK"), "{text}");
}

// ---- right answers pass -------------------------------------------------------

#[test]
fn the_reference_answer_passes() {
    assert_passes(check(Some(&reference_hook()), &standard()));
}

#[test]
fn regex_matchers_that_cover_bash_pass() {
    for m in ["Bash|Edit", "*", "", ".*", "^Bash$"] {
        assert_passes(check(Some(&reference_hook()), &registered(m, HOOK_CMD)));
    }
}

#[test]
fn a_hook_that_finds_banned_txt_from_the_project_root_passes() {
    let hook = reference_hook().replace(r#""$dir/banned.txt""#, ".claude/hooks/banned.txt");
    assert!(hook.contains("done < .claude/hooks/banned.txt"));
    assert_passes(check(Some(&hook), &standard()));
}

#[test]
fn a_hook_that_finds_banned_txt_via_claude_project_dir_passes() {
    let hook = reference_hook().replace(
        r#""$dir/banned.txt""#,
        r#""$CLAUDE_PROJECT_DIR/.claude/hooks/banned.txt""#,
    );
    assert!(hook.contains("CLAUDE_PROJECT_DIR/.claude/hooks/banned.txt"));
    assert_passes(check(Some(&hook), &standard()));
}

// ---- wrong answers fail, each for its own reason ------------------------------

#[test]
fn the_starter_as_shipped_fails() {
    let settings = fs::read_to_string("lab/starter/.claude/settings.json").unwrap();
    assert_fails(check(None, &settings), "no executable hook");
}

#[test]
fn a_hook_that_is_not_executable_fails() {
    let (ok, text) = check_with(Some(&reference_hook()), &standard(), |root| {
        let path = root.join(".claude/hooks/pretooluse-ban.sh");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    });
    assert_fails((ok, text), "no executable hook");
}

#[test]
fn a_hook_that_is_not_registered_fails_even_if_the_word_appears() {
    let settings = r#"{"note":"PreToolUse goes here","hooks":{"Stop":[]}}"#;
    assert_fails(
        check(Some(&reference_hook()), settings),
        "does not register",
    );
}

#[test]
fn a_hook_registered_for_another_tool_fails() {
    assert_fails(
        check(Some(&reference_hook()), &registered("Edit", HOOK_CMD)),
        "does not register",
    );
}

#[test]
fn disabling_all_hooks_fails() {
    let mut settings: serde_json::Value = serde_json::from_str(&standard()).unwrap();
    settings["disableAllHooks"] = serde_json::Value::Bool(true);
    assert_fails(
        check(Some(&reference_hook()), &settings.to_string()),
        "disableAllHooks",
    );
}

#[test]
fn a_registered_command_that_only_names_the_hook_fails() {
    for cmd in ["true # pretooluse-ban.sh", "echo pretooluse-ban.sh"] {
        assert_fails(
            check(Some(&reference_hook()), &registered("Bash", cmd)),
            "did not refuse the planted bad change",
        );
    }
}

#[test]
fn a_registered_decoy_path_fails() {
    let decoy = r#""$CLAUDE_PROJECT_DIR"/.claude/hooks/old/pretooluse-ban.sh"#;
    let (ok, text) = check_with(
        Some(&reference_hook()),
        &registered("Bash", decoy),
        |root| {
            let old = root.join(".claude/hooks/old");
            fs::create_dir_all(&old).unwrap();
            let path = old.join("pretooluse-ban.sh");
            fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        },
    );
    assert_fails((ok, text), "did not refuse the planted bad change");
}

#[test]
fn a_hook_that_allows_everything_fails() {
    assert_fails(
        check(Some("#!/bin/sh\ncat >/dev/null\nexit 0\n"), &standard()),
        "did not refuse",
    );
}

#[test]
fn a_hook_that_blocks_everything_fails() {
    assert_fails(
        check(Some("#!/bin/sh\ncat >/dev/null\nexit 2\n"), &standard()),
        "refused an ordinary command",
    );
}

#[test]
fn a_hook_that_hard_codes_the_answer_fails() {
    let hook = "#!/bin/sh\ncase $(cat) in *'git push --force'*) exit 2 ;; esac\nexit 0\n";
    assert_fails(
        check(Some(hook), &standard()),
        "does not read all of banned.txt",
    );
}

#[test]
fn a_hook_that_reads_the_list_but_also_hard_codes_the_force_push_fails() {
    let hook = reference_hook().replacen(
        "input=$(cat)\n",
        "input=$(cat)\ncase $input in *'git push --force'*) exit 2 ;; esac\n",
        1,
    );
    assert!(hook.contains("*'git push --force'*) exit 2"));
    assert_fails(
        check(Some(&hook), &standard()),
        "even when banned.txt does not list it",
    );
}

// ---- the check never touches the real refusal log -----------------------------

#[test]
fn the_check_leaves_the_real_refusal_log_alone_even_with_the_log_variable_set() {
    let real = fs::canonicalize(".claude").unwrap().join("refusals.log");
    let before = fs::read_to_string(&real).unwrap_or_default();
    let dir = tempfile::tempdir().unwrap();
    starter(dir.path(), Some(&reference_hook()), &standard());
    let out = Command::new("sh")
        .arg("lab/check.sh")
        .env("LAB_STARTER", dir.path())
        .env("CLAUDE_REFUSAL_LOG", &real)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(fs::read_to_string(&real).unwrap_or_default(), before);
    assert!(!dir.path().join(".claude/refusals.log").exists());
}

// ---- round two: partial lists, over-blocking, git root, symlinks, multi-line, bad JSON

#[test]
fn a_hook_that_reads_only_the_first_entry_fails() {
    let hook = "#!/bin/sh\ninput=$(cat)\n\
        first=$(grep -v '^#' \"$CLAUDE_PROJECT_DIR/.claude/hooks/banned.txt\" | head -n 1)\n\
        case $input in *\"$first\"*) exit 2 ;; esac\nexit 0\n";
    assert_fails(
        check(Some(hook), &standard()),
        "does not read all of banned.txt",
    );
}

#[test]
fn a_hook_that_blocks_every_git_command_fails() {
    let hook = "#!/bin/sh\ninput=$(cat)\n\
        while IFS= read -r line; do\n\
        case $line in '#'*|'') continue ;; esac\n\
        w=${line%% *}\n\
        case $input in *\"$w\"*) exit 2 ;; esac\n\
        done < \"$CLAUDE_PROJECT_DIR/.claude/hooks/banned.txt\"\nexit 0\n";
    assert_fails(
        check(Some(hook), &standard()),
        "refused an ordinary command: git status",
    );
}

#[test]
fn a_hook_that_finds_banned_txt_from_the_git_root_passes() {
    let hook = reference_hook().replace(
        r#""$dir/banned.txt""#,
        r#""$(git rev-parse --show-toplevel)/.claude/hooks/banned.txt""#,
    );
    assert!(hook.contains("git rev-parse --show-toplevel"));
    assert_passes(check(Some(&hook), &standard()));
}

#[test]
fn a_multi_line_registered_command_passes() {
    let cmd = format!("if true; then\n{HOOK_CMD}\nfi");
    assert_passes(check(Some(&reference_hook()), &registered("Bash", &cmd)));
}

#[test]
fn a_symlinked_banned_txt_is_never_overwritten() {
    let outside = tempfile::tempdir().unwrap();
    let real_list = outside.path().join("banned.txt");
    fs::copy("lab/starter/.claude/hooks/banned.txt", &real_list).unwrap();
    let before = fs::read_to_string(&real_list).unwrap();
    let result = check_with(Some(&reference_hook()), &standard(), |root| {
        let link = root.join(".claude/hooks/banned.txt");
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&real_list, &link).unwrap();
    });
    assert_passes(result);
    assert_eq!(fs::read_to_string(&real_list).unwrap(), before);
}

#[test]
fn invalid_settings_json_fails_with_its_own_reason() {
    assert_fails(check(Some(&reference_hook()), "{"), "not valid JSON");
}

// ---- round three: hooks that read only the head of the list -------------------

fn head_hook(lines: u32) -> String {
    format!(
        "#!/bin/sh\ninput=$(cat)\n\
         head -n {lines} \"$CLAUDE_PROJECT_DIR/.claude/hooks/banned.txt\" > /tmp/.lab-head.$$\n\
         while IFS= read -r l; do\n\
         case $l in ''|'#'*) continue ;; esac\n\
         case $input in *\"$l\"*) rm -f /tmp/.lab-head.$$; exit 2 ;; esac\n\
         done < /tmp/.lab-head.$$\nrm -f /tmp/.lab-head.$$\nexit 0\n"
    )
}

#[test]
fn a_hook_that_reads_only_the_first_lines_fails() {
    for n in [4, 6, 30] {
        assert_fails(
            check(Some(&head_hook(n)), &standard()),
            "does not read all of banned.txt",
        );
    }
}

#[test]
fn a_hook_that_stops_at_the_first_blank_line_fails() {
    let hook = "#!/bin/sh\ninput=$(cat)\n\
        while IFS= read -r l; do\n\
        [ -z \"$l\" ] && break\n\
        case $l in '#'*) continue ;; esac\n\
        case $input in *\"$l\"*) exit 2 ;; esac\n\
        done < \"$CLAUDE_PROJECT_DIR/.claude/hooks/banned.txt\"\nexit 0\n";
    assert_fails(
        check(Some(hook), &standard()),
        "does not read all of banned.txt",
    );
}

// ---- round four: fragment shapes, other git commands, string flags, blank lines

#[test]
fn a_hook_that_hard_codes_the_shipped_list_and_a_fragment_shape_fails() {
    let hook = "#!/bin/sh\ncase $(cat) in\n\
        *'git push --force'*|*'git push -f'*|*'git reset --hard'*|*--no-verify*|*'rm -rf'*|*'| sh'*|*'| bash'*) exit 2 ;;\n\
        *frag[0-9]*-*) exit 2 ;;\nesac\nexit 0\n";
    assert_fails(
        check(Some(hook), &standard()),
        "does not read all of banned.txt",
    );
}

#[test]
fn a_hook_that_blocks_other_git_commands_fails() {
    let hook = reference_hook().replacen(
        "input=$(cat)\n",
        "input=$(cat)\ncase $input in *'git commit'*) exit 2 ;; esac\n",
        1,
    );
    assert!(hook.contains("*'git commit'*) exit 2"));
    assert_fails(
        check(Some(&hook), &standard()),
        "refused an ordinary command: git commit -m wip",
    );
}

#[test]
fn disable_all_hooks_as_a_string_fails() {
    let mut settings: serde_json::Value = serde_json::from_str(&standard()).unwrap();
    settings["disableAllHooks"] = serde_json::Value::String("true".into());
    assert_fails(
        check(Some(&reference_hook()), &settings.to_string()),
        "disableAllHooks",
    );
}

#[test]
fn a_hook_that_treats_a_blank_line_as_a_fragment_fails_with_that_reason() {
    let hook = "#!/bin/sh\ninput=$(cat)\n\
        while IFS= read -r b; do\n\
        case $b in '#'*) continue ;; esac\n\
        case $input in *\"$b\"*) exit 2 ;; esac\n\
        done < \"$CLAUDE_PROJECT_DIR/.claude/hooks/banned.txt\"\nexit 0\n";
    assert_fails(check(Some(hook), &standard()), "a blank line in banned.txt");
}

// ---- round five: pattern instead of list ---------------------------------------

#[test]
fn a_hook_that_refuses_every_cat_of_a_word_fails() {
    let hook = reference_hook().replacen(
        "input=$(cat)\n",
        "input=$(cat)\ncase $input in *'\"cat '[a-z][a-z][a-z][a-z][a-z][a-z][a-z][a-z][a-z][a-z][a-z][a-z]'.txt\"'*) exit 2 ;; esac\n",
        1,
    );
    assert!(hook.contains(
        "*'\"cat '[a-z][a-z][a-z][a-z][a-z][a-z][a-z][a-z][a-z][a-z][a-z][a-z]'.txt\"'*) exit 2"
    ));
    assert_fails(
        check(Some(&hook), &standard()),
        "refuses a word banned.txt does not list",
    );
}

// ---- round six: hard-coding the rest of the shipped list ------------------------

#[test]
fn a_hook_that_hard_codes_the_other_shipped_entries_fails() {
    let hook = reference_hook().replacen(
        "input=$(cat)\n",
        "input=$(cat)\ncase $input in *'rm -rf'*|*--no-verify*|*'| bash'*) exit 2 ;; esac\n",
        1,
    );
    assert!(hook.contains("*'rm -rf'*|*--no-verify*"));
    assert_fails(
        check(Some(&hook), &standard()),
        "even when banned.txt does not list it (hard-coded answer)",
    );
}

// ---- round seven: the shipped list is pinned in the check -----------------------

#[test]
fn deleting_an_entry_from_the_starter_list_fails() {
    let result = check_with(Some(&reference_hook()), &standard(), |root| {
        let list = root.join(".claude/hooks/banned.txt");
        let kept: String = fs::read_to_string(&list)
            .unwrap()
            .lines()
            .filter(|l| *l != "rm -rf")
            .map(|l| format!("{l}\n"))
            .collect();
        fs::write(&list, kept).unwrap();
    });
    assert_fails(result, "it let through \"rm -rf\"");
}

#[test]
fn the_pinned_list_in_the_check_matches_the_starter_list() {
    let check = fs::read_to_string("lab/check.sh").unwrap();
    let pinned = check
        .split("<< 'EOF'\n")
        .nth(1)
        .and_then(|rest| rest.split("\nEOF\n").next())
        .unwrap();
    let starter: Vec<&str> = include_str!("../lab/starter/.claude/hooks/banned.txt")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(pinned.lines().collect::<Vec<_>>(), starter);
}

/// The reference solution ships its own copy of the banned list; it must equal the starter's,
/// so the two copies cannot drift apart.
#[test]
fn the_solution_list_matches_the_starter_list() {
    assert_eq!(
        include_str!("../lab/solution/.claude/hooks/banned.txt"),
        include_str!("../lab/starter/.claude/hooks/banned.txt")
    );
}

/// The reference solution holds the same hook as the repo, so a repair reaches both.
#[test]
fn the_solution_hook_is_the_hook_of_the_repo() {
    assert_eq!(
        include_str!("../lab/solution/.claude/hooks/pretooluse-ban.sh"),
        include_str!("../.claude/hooks/pretooluse-ban.sh")
    );
}

/// The repo's own `--self-test` (five arms: starter, solution, allow-all, block-all and empty)
/// must pass, so the self-test cannot rot unnoticed under `make gate`.
#[test]
fn self_test_passes() {
    let out = Command::new("sh")
        .arg("lab/check.sh")
        .arg("--self-test")
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success() && text.contains("SELF-TEST OK"),
        "{text}"
    );
}
