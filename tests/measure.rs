//! The L11 measurement script counts refusals and rework from the log and the git history.

use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?} failed");
}

fn measure(dir: &Path) -> String {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/measure.sh");
    let out = Command::new("sh")
        .arg(script)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn counts_refusals_commits_reverts_and_rework() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    git(d, &["init", "-q"]);
    for subject in [
        "add store",
        "fix store",
        "Revert \"fix store\"",
        "rework cli",
    ] {
        git(d, &["commit", "-q", "--allow-empty", "-m", subject]);
    }
    std::fs::create_dir(d.join(".claude")).unwrap();
    std::fs::write(
        d.join(".claude/refusals.log"),
        "t\tpretooluse\trm -rf\nt\tstop\tcargo test\nt\tpretooluse\tgit push --force\n",
    )
    .unwrap();
    assert_eq!(
        measure(d),
        "refusals=3\npretooluse=2\nstop=1\ncommits=4\nreverts=1\nrework=2\n"
    );
}

#[test]
fn no_log_means_no_refusals() {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q"]);
    git(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "add store"],
    );
    assert_eq!(
        measure(dir.path()),
        "refusals=0\npretooluse=0\nstop=0\ncommits=1\nreverts=0\nrework=0\n"
    );
}

#[test]
fn example_history_has_the_subjects_the_narration_names() {
    let dir = tempfile::tempdir().unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/example-history.sh");
    let repo = dir.path().join("example");
    let out = Command::new("sh").arg(script).arg(&repo).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "stuff\nwip\nRevert \"fix store\"\nfix store\nadd store\n"
    );
    assert_eq!(
        measure(&repo),
        "refusals=0\npretooluse=0\nstop=0\ncommits=5\nreverts=1\nrework=1\n"
    );
}
