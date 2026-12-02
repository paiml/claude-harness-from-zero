//! The coverage gate must pass at exactly 100 percent and fail below it.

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
