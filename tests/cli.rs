use std::process::Command;

fn tasks(dir: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_tasks"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

#[test]
fn binary_adds_and_lists() {
    let d = tempfile::tempdir().unwrap();
    assert!(tasks(d.path(), &["add", "hello", "world"]).status.success());
    let out = tasks(d.path(), &["list"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "1 [ ] hello world\n");
}

#[test]
fn binary_fails_with_usage() {
    let d = tempfile::tempdir().unwrap();
    let out = tasks(d.path(), &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage"));
}
