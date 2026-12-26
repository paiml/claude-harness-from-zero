//! scripts/shell-lint.sh is red for a script with an error, counts warnings, and says when it measured nothing.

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
        fs::write(Path::new(repo.path()).join(name), text).unwrap();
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
    for name in ["bad.sh", "bad", "two words.sh"] {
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
        (vec![GOOD], "8.1.0", "no such word", "did not refuse"),
        (vec![GOOD, broken], "8.1.0", "eval", "no report"),
        (vec![], "8.1.0", "eval", "no shell file"),
    ] {
        let (code, said) = lint(&files, version, word);
        assert_eq!(code, Some(2), "{reason}: {said}");
        assert!(said.contains(reason), "{reason}: {said}");
    }
}
