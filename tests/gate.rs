//! The coverage gate must pass at exactly 100 percent and fail below it.

use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output};

fn gate(json: &str, step: &str) -> Output {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("coverage.json");
    std::fs::write(&file, json).unwrap();
    Command::new("sh")
        .args(["scripts/coverage-gate.sh", step])
        .env("COVERAGE_JSON", &file)
        .env("COVERAGE_GENERATE", "0")
        .output()
        .unwrap()
}

fn export(count: u32, covered: u32) -> String {
    format!(
        r#"{{"data":[{{"files":[{{"summary":{{"lines":{{"count":1,"covered":0}}}}}}],"totals":{{"lines":{{"count":{count},"covered":{covered},"percent":0}}}}}}],"type":"llvm.coverage.json.export"}}"#
    )
}

#[test]
fn full_coverage_passes() {
    let out = gate(&export(40, 40), "coverage");
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("40 of 40"));
}

#[test]
fn one_missed_line_fails() {
    let out = gate(&export(40, 39), "coverage");
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("100 percent is required"));
}

#[test]
fn an_empty_report_fails() {
    let out = gate("{}", "coverage");
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no line counts"));
}

#[test]
fn an_unknown_step_is_a_usage_error() {
    let out = gate(&export(1, 1), "nonsense");
    assert_eq!(out.status.code(), Some(2));
}

/// Stands in for `cargo llvm-cov` and keeps its data in the same way: `test --no-report` adds the lines that the tests
/// ran to what is there, and only `clean` deletes it. The file `tests` holds these lines, and the code has two.
const CARGO: &str = r#"#!/bin/sh
set -eu
dir=$(dirname "$0")
case "$*" in
  "llvm-cov clean --workspace") rm -f "$dir/data" ;;
  "llvm-cov test --no-report") cat "$dir/tests" >> "$dir/data" ;;
  "llvm-cov report --json --output-path "*)
    printf '{"lines":{"count":2,"covered":%d}}' "$(sort -u "$dir/data" | wc -l)" > "$5" ;;
  *) echo "unknown: $*" >&2; exit 9 ;;
esac
"#;

/// The gate measures again for each run: a line that no test runs any more is a missed line, also after a green run.
#[test]
fn a_test_that_is_removed_after_a_green_run_makes_the_gate_red() {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in [("cargo", CARGO), ("pmat", "#!/bin/sh\n")] {
        let file = dir.path().join(name);
        std::fs::write(&file, text).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let run = |tests: &str| {
        std::fs::write(dir.path().join("tests"), tests).unwrap();
        let path = format!(
            "{}:{}",
            dir.path().display(),
            std::env::var("PATH").unwrap()
        );
        Command::new("sh")
            .args(["scripts/coverage-gate.sh", "coverage"])
            .env("PATH", path)
            .env("COVERAGE_JSON", dir.path().join("coverage.json"))
            .env_remove("COVERAGE_GENERATE")
            .output()
            .unwrap()
    };
    let green = run("line 1\nline 2\n");
    assert!(
        green.status.success(),
        "{}",
        String::from_utf8_lossy(&green.stderr)
    );
    let red = run("line 1\n");
    assert_eq!(
        red.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&red.stdout)
    );
    assert!(String::from_utf8_lossy(&red.stderr).contains("1 of 2 lines covered"));
    assert!(run("line 1\nline 2\n").status.success());
}
