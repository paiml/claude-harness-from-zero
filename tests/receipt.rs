//! "No receipt, not done": the receipt script must refuse when a falsification test is missing.

use std::process::Command;

fn receipt(contracts: &std::path::Path, tests: &std::path::Path) -> std::process::Output {
    Command::new("sh")
        .arg("scripts/receipt.sh")
        .env("CONTRACTS_DIR", contracts)
        .env("CONTRACT_TESTS", tests)
        .output()
        .unwrap()
}

#[test]
fn a_contract_without_its_tests_gets_no_receipt() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::copy("contracts/task-store-v1.yaml", dir.path().join("c.yaml")).unwrap();
    let empty = dir.path().join("no-tests.rs");
    std::fs::write(&empty, "// no tests here\n").unwrap();
    let out = receipt(dir.path(), &empty);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no test falsify_ts_001"));
}

#[test]
fn an_invalid_contract_gets_no_receipt() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("c.yaml"), "metadata: {}\n").unwrap();
    let out = receipt(dir.path(), std::path::Path::new("tests/contract.rs"));
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("does not validate"));
}

/// The receipt with a cargo that only prints what it is told: each run of one test says that it ended with `ended`, and
/// the run of FALSIFY-TS-007 also says that `refused` planted faults were refused.
fn receipt_of_runs(contract: &str, ended: &str, refused: usize) -> std::process::Output {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("c.yaml"), contract).unwrap();
    let script = r#"cargo() { [ "${5:-}" != falsify_ts_007_ ] || printf '%s' "$REFUSED"; echo "test ${5:-}t ... $ENDED"; }; . scripts/receipt.sh"#;
    Command::new("sh")
        .args(["-c", script])
        .env("CONTRACTS_DIR", dir.path())
        .env("ENDED", ended)
        .env("REFUSED", "fault refused: one\n".repeat(refused))
        .output()
        .unwrap()
}

#[test]
fn a_receipt_needs_each_test_to_run_and_each_stated_fault_to_be_refused() {
    let store = std::fs::read_to_string("contracts/task-store-v1.yaml").unwrap();
    assert!(receipt_of_runs(&store, "ok", 9).status.success());
    let refusal = |contract: &str, ended: &str, refused: usize| {
        let out = receipt_of_runs(contract, ended, refused);
        assert_eq!(out.status.code(), Some(1));
        String::from_utf8(out.stderr).unwrap()
    };
    assert!(refusal(&store, "ignored", 9).contains("did not run"));
    assert!(refusal(&store, "ok", 8).contains("states 9 planted faults, 8 were refused"));
    assert!(refusal(&store, "ok", 0).contains("states 9 planted faults, 0 were refused"));
    let silent = store.replace("each of 9 planted faults", "each fault");
    assert_ne!(silent, store);
    assert!(refusal(&silent, "ok", 0).contains("states no planted fault"));
}

#[test]
fn a_directory_with_no_contracts_gets_no_receipt() {
    let dir = tempfile::tempdir().unwrap();
    let out = receipt(dir.path(), std::path::Path::new("tests/contract.rs"));
    assert_eq!(out.status.code(), Some(1));
}
