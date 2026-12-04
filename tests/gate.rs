//! The coverage gate must pass at exactly 100 percent and fail below it.
//!
//! The gate reads its numbers from `pmat query --coverage --format json`. These tests
//! put a fake `pmat` (via the PMAT variable) in front of the gate, which prints a fixture
//! in the same shape pmat prints, so the gate's decision is tested without a build.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

fn function(covered: u32, total: u32) -> String {
    let pct = if total == 0 {
        0.0
    } else {
        100.0 * f64::from(covered) / f64::from(total)
    };
    let status = if total == 0 { "no_data" } else { "full" };
    format!(
        "{{\n  \"function_name\": \"f\",\n  \"definition_type\": \"function\",\n  \"line_coverage_pct\": {pct},\n  \"lines_covered\": {covered},\n  \"lines_total\": {total},\n  \"missed_lines\": {missed},\n  \"coverage_status\": \"{status}\"\n}}",
        missed = total - covered,
    )
}

fn struct_entry() -> &'static str {
    r#"{
  "function_name": "S",
  "definition_type": "struct",
  "line_coverage_pct": 0.0,
  "lines_covered": 0,
  "lines_total": 0,
  "missed_lines": 0,
  "coverage_status": "no_data"
}"#
}

/// Runs the coverage step with `report` as the pmat output.
fn gate(dir: &Path, report: &str, step: &str) -> Output {
    let fixture = dir.join("report.json");
    std::fs::write(&fixture, report).unwrap();
    let fake = dir.join("pmat");
    std::fs::write(&fake, format!("#!/bin/sh\ncat '{}'\n", fixture.display())).unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    Command::new("sh")
        .args(["scripts/coverage-gate.sh", step])
        .env("PMAT", &fake)
        .env("COVERAGE_JSON", dir.join("coverage.json"))
        .env("COVERAGE_GENERATE", "0")
        .output()
        .unwrap()
}

fn report(entries: &[String]) -> String {
    format!("[\n{}\n]", entries.join(",\n"))
}

#[test]
fn full_coverage_passes() {
    let dir = tempfile::tempdir().unwrap();
    let r = report(&[function(8, 8), function(13, 13), struct_entry().to_string()]);
    let out = gate(dir.path(), &r, "coverage");
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("21 of 21 lines covered (100 percent)"));
}

#[test]
fn one_missed_line_fails() {
    let dir = tempfile::tempdir().unwrap();
    let r = report(&[function(8, 8), function(12, 13)]);
    let out = gate(dir.path(), &r, "coverage");
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("20 of 21 lines covered, 100 percent is required"));
}

#[test]
fn a_function_without_line_data_fails() {
    let dir = tempfile::tempdir().unwrap();
    let r = report(&[function(8, 8), function(0, 0)]);
    let out = gate(dir.path(), &r, "coverage");
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("100 percent is required"));
}

#[test]
fn an_empty_report_fails() {
    let dir = tempfile::tempdir().unwrap();
    let out = gate(dir.path(), "[]", "coverage");
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no function line counts"));
}

#[test]
fn an_unknown_step_is_a_usage_error() {
    let dir = tempfile::tempdir().unwrap();
    let out = gate(dir.path(), &report(&[function(1, 1)]), "nonsense");
    assert_eq!(out.status.code(), Some(2));
}
