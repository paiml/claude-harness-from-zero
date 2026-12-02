//! The worktree target must do what docs/SANDBOX.md says (checked with `make -n`: nothing runs).

use std::process::Command;

fn dry_run(target: &str) -> String {
    let out = Command::new("make")
        .args(["-n", target, "NAME=demo"])
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn worktree_target_creates_a_branch_and_starts_claude() {
    let plan = dry_run("claude-worktree");
    assert!(plan.contains("git worktree add -b claude/demo ../tasks-claude-demo"));
    assert!(plan.contains("claude"));
}

#[test]
fn clean_target_removes_worktree_and_branch() {
    let plan = dry_run("claude-worktree-clean");
    assert!(plan.contains("git worktree remove --force ../tasks-claude-demo"));
    assert!(plan.contains("git branch -D claude/demo"));
}
