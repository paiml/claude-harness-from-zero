//! scripts/shell-lint.sh is red for a script that is broken or has an error, counts warnings, and says when it measured nothing.

use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

/// Stands in for bashrs, so that `cargo test` runs without it: each line with `eval` is an error, each with `rm` a warning.
const STAND_IN: &str = r#"#!/bin/sh
if [ "$1" = --version ]; then echo "bashrs VERSION (commit: unknown)"; exit 0; fi
for file; do :; done
grep -q BROKEN "$file" && exit 0
echo "a line of the log"
e=$(grep -c "$WORD" "$file") w=$(grep -c '^rm' "$file")
jq -n --argjson e "$e" --argjson w "$w" '{diagnostics: [range($e) | {severity: "error", code: "SEC001", message: "eval", span: {start_line: 2}}], summary: {errors: $e, warnings: $w}}'
exit 2
"#;

fn lint(files: &[(&str, &str)], version: &str, word: &str) -> (Option<i32>, String) {
    let (repo, tools) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let tool = tools.path().join("bashrs");
    fs::write(&tool, STAND_IN.replace("VERSION", version)).unwrap();
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    let git = Command::new("git")
        .args(["init", "-q"])
        .current_dir(repo.path())
        .status();
    assert!(git.unwrap().success());
    for (name, text) in files {
        let file = Path::new(repo.path()).join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let path = format!(
        "{}:{}",
        tools.path().display(),
        std::env::var("PATH").unwrap()
    );
    let out = Command::new("sh")
        .arg("scripts/shell-lint.sh")
        .arg(repo.path())
        .env("PATH", path)
        .env("WORD", word)
        .output()
        .unwrap();
    let text = [out.stdout, out.stderr].concat();
    (out.status.code(), String::from_utf8(text).unwrap())
}

const GOOD: (&str, &str) = ("good.sh", "echo hello\n");

#[test]
fn warnings_are_counted_and_do_not_stop_the_gate() {
    let hook = ("hook", "#!/usr/bin/env bash\nrm a\nrm b\n");
    let (code, said) = lint(&[GOOD, hook, ("notes.txt", "eval\n")], "8.1.0", "eval");
    assert_eq!(code, Some(0), "{said}");
    assert!(said.contains("hook: 0 errors, 2 warnings"), "{said}");
    assert!(said.contains("2 shell files, 0 errors, 2 warnings"));
}

#[test]
fn a_planted_fault_is_red_in_each_kind_of_shell_file() {
    let line = "#!/bin/sh\neval \"$1\"\n";
    for name in ["bad.sh", "bad", "two words.sh", "schön.sh"] {
        let (code, said) = lint(&[GOOD, (name, line)], "8.1.0", "eval");
        assert_eq!(code, Some(1), "{name}: {said}");
        let wanted = format!("error in {name}: SEC001 in line 2: eval");
        assert!(said.contains(&wanted), "{said}");
    }
}

#[test]
fn nothing_measured_is_not_green() {
    let broken = ("broken.sh", "# BROKEN\n");
    for (files, version, word, reason) in [
        (vec![GOOD], "8.0.0", "eval", "needs bashrs 8.1.0"),
        (vec![GOOD], "8.1.0-rc.1", "eval", "needs bashrs 8.1.0"),
        (vec![GOOD], "8.1.0", "no such word", "did not refuse"),
        (vec![GOOD, broken], "8.1.0", "eval", "no report"),
        (vec![], "8.1.0", "eval", "no shell file"),
    ] {
        let (code, said) = lint(&files, version, word);
        assert_eq!(code, Some(2), "{reason}: {said}");
        assert!(said.contains(reason), "{reason}: {said}");
    }
}

/// bashrs 8.1.0 calls most of these clean, so the shell itself has to read them.
#[test]
fn a_script_that_the_shell_cannot_read_is_red() {
    for text in [
        "if true; then\necho a\n",
        "for a in 1 2; do\necho a\n",
        "case a in\na) echo a ;;\n",
        "if true\necho a\nfi\n",
        "f() {\necho a\n",
        "echo \"$(date\"\n",
    ] {
        for first in ["#!/bin/sh\n", "#!/usr/bin/env bash\n"] {
            let script = format!("{first}{text}");
            let (code, said) = lint(&[GOOD, ("broken", &script)], "8.1.0", "eval");
            assert_eq!(code, Some(1), "{script}{said}");
            assert!(said.contains("sh cannot read it"), "{script}{said}");
        }
    }
    // The first line says which shell reads the file: sh does not know this one.
    let bash = ("list", "#!/bin/bash\na=(1 2)\necho \"${a[@]}\"\n");
    assert_eq!(lint(&[GOOD, bash], "8.1.0", "eval").0, Some(0));
}

#[test]
fn a_rule_is_switched_off_only_with_a_reason() {
    // bashrs takes a blank behind the sign too.
    for comment in [
        "bashrs disable-file=SEC001",
        "bashrs disable-next-line= SEC001",
        "bashrs disable = SEC001",
        "shellcheck disable=SC2086",
    ] {
        let text = format!("# {comment}\necho a\n");
        let (code, said) = lint(&[("off.sh", &text)], "8.1.0", "eval");
        assert_eq!(code, Some(1), "{comment}: {said}");
        assert!(said.contains("switches a rule off"), "{said}");
    }
    let off = ("off.sh", "# bashrs disable-file=SEC001\necho a\n");
    let list = "scripts/shell-lint-allowed.txt";
    let reason = "disable-file SEC001: this text comes from us, not from a user\n";
    for (line, wanted) in [
        (format!("off.sh {reason}"), 0),
        ("off.sh disable-file SEC001: why\n".to_string(), 1),
        (format!("other.sh {reason}"), 1),
    ] {
        let (code, said) = lint(&[off, (list, &line)], "8.1.0", "eval");
        assert_eq!(code, Some(wanted), "{line}{said}");
    }
}
