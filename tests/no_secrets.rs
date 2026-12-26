//! scripts/no-secrets.sh finds a key in a file of the repo, names the file and does not print the key.

use std::{fs, path::Path, process::Command};

fn scan(dir: &Path) -> (Option<i32>, String) {
    let out = Command::new("sh")
        .arg("scripts/no-secrets.sh")
        .arg(dir)
        .output()
        .unwrap();
    let text = [out.stdout, out.stderr].concat();
    (out.status.code(), String::from_utf8(text).unwrap())
}

#[test]
fn this_repo_holds_no_key() {
    let (code, said) = scan(Path::new("."));
    assert_eq!(code, Some(0), "{said}");
    assert!(said.starts_with("no keys found in "));
}

#[test]
fn each_kind_of_key_is_found_and_not_printed() {
    let dir = tempfile::tempdir().unwrap();
    let git = |words: &[&str]| {
        let mut git = Command::new("git");
        let done = git.args(words).current_dir(dir.path()).status();
        assert!(done.unwrap().success());
    };
    git(&["init", "-q"]);
    assert_eq!(scan(dir.path()).0, Some(2), "an empty repo proves nothing");
    git(&["config", "color.grep", "always"]);
    let long = "a1B2".repeat(20);
    // The keys are put together here, so that this file holds none.
    let keys = [
        format!("ghp{}{}", "_", &long[..36]),
        format!("github{}{}", "_pat_", &long[..60]),
        format!("sk-{}{}", "ant-", &long[..40]),
        format!("sk-{}{}", "proj-", &long[..40]),
        format!("AK{}{}", "IA", "ABCD1234".repeat(2)),
        format!("AS{}{}", "IA", "ABCD1234".repeat(2)),
        format!("AI{}{}", "za", &long[..35]),
        format!("xox{}{}", "b-", &long[..24]),
        format!("sk{}{}", "_live_", &long[..24]),
        format!("-----BEGIN {} KEY-----", "RSA PRIVATE"),
        format!("-----BEGIN PGP {} KEY BLOCK-----", "PRIVATE"),
    ];
    for (at, key) in keys.iter().enumerate() {
        // A colon in the name, and a file that git does not know yet, must not hide a key.
        fs::write(dir.path().join("a:b.txt"), format!("one\nkey={key}\n")).unwrap();
        if at % 2 == 0 {
            git(&["add", "a:b.txt"]);
        }
        let expected = (Some(1), "a key stands in a:b.txt\n".to_string());
        assert_eq!(scan(dir.path()), expected, "key {at}");
        git(&["rm", "-q", "-f", "--cached", "--ignore-unmatch", "a:b.txt"]);
    }
}

#[test]
fn a_folder_without_git_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(scan(dir.path()).0, Some(2));
}
