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

/// A tracked file that .gitignore names, a binary file and a UTF-16 file can hold a key, too.
#[test]
fn a_key_is_found_in_each_kind_of_file() {
    let key = format!("ghp{}{}", "_", "a1B2".repeat(9));
    let wide = |order: fn(u16) -> [u8; 2]| -> Vec<u8> {
        let text = format!("\u{feff}key={key}\n");
        text.encode_utf16().flat_map(order).collect()
    };
    let kinds: [(&str, Vec<u8>); 7] = [
        ("ignored.txt", key.clone().into_bytes()),
        ("marked.bin", key.clone().into_bytes()),
        ("undiffed.lock", key.clone().into_bytes()),
        ("zero.dat", format!("a\0b\n{key}\0").into_bytes()),
        ("little.txt", wide(u16::to_le_bytes)),
        ("big.txt", wide(u16::to_be_bytes)),
        ("schön \"1\".txt", key.clone().into_bytes()),
    ];
    for (name, bytes) in kinds {
        let dir = tempfile::tempdir().unwrap();
        let put = |name: &str, bytes: &[u8]| fs::write(dir.path().join(name), bytes).unwrap();
        put(name, &bytes);
        put(".gitignore", b"ignored.txt\n");
        put(".gitattributes", b"*.bin binary\n*.lock -diff\n");
        for words in [vec!["init", "-q"], vec!["add", "-f", name]] {
            let mut git = Command::new("git");
            let done = git.args(words).current_dir(dir.path()).status();
            assert!(done.unwrap().success());
        }
        let expected = (Some(1), format!("a key stands in {name}\n"));
        assert_eq!(scan(dir.path()), expected);
        // A tracked file that is not there cannot be read, and that is not green.
        fs::remove_file(dir.path().join(name)).unwrap();
        let (code, said) = scan(dir.path());
        assert_eq!(code, Some(2), "{said}");
        assert!(said.contains("cannot read"), "{said}");
    }
}

/// A search that does not run has found nothing out.
#[test]
fn a_search_that_fails_is_not_green() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let repo = tempfile::tempdir().unwrap();
    fs::write(repo.path().join("a.txt"), "one\n").unwrap();
    let mut git = Command::new("git");
    git.args(["init", "-q"]).arg(repo.path());
    assert!(git.status().unwrap().success());
    let find = |tool: &str| {
        let path = std::env::var("PATH").unwrap();
        let mut all = path.split(':').map(|p| Path::new(p).join(tool));
        all.find(|p| p.is_file()).unwrap()
    };
    for (grep, reason) in [
        (None, "there is no grep"),
        (Some("exit 2"), "the search in a.txt failed"),
        (Some("exit 127"), "the search in a.txt failed"),
    ] {
        let tools = tempfile::tempdir().unwrap();
        for tool in ["sh", "git", "tr"] {
            symlink(find(tool), tools.path().join(tool)).unwrap();
        }
        if let Some(line) = grep {
            let file = tools.path().join("grep");
            fs::write(&file, format!("#!/bin/sh\n{line}\n")).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let out = Command::new("sh")
            .arg("scripts/no-secrets.sh")
            .arg(repo.path())
            .env("PATH", tools.path())
            .output()
            .unwrap();
        let said = String::from_utf8([out.stdout, out.stderr].concat()).unwrap();
        assert_eq!(out.status.code(), Some(2), "{reason}: {said}");
        assert!(said.contains(reason), "{reason}: {said}");
    }
}
