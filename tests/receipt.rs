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

#[test]
fn a_directory_with_no_contracts_gets_no_receipt() {
    let dir = tempfile::tempdir().unwrap();
    let out = receipt(dir.path(), std::path::Path::new("tests/contract.rs"));
    assert_eq!(out.status.code(), Some(1));
}
