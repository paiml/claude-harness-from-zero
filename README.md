# claude-harness-from-zero

[![CI](https://github.com/paiml/claude-harness-from-zero/actions/workflows/ci.yml/badge.svg)](https://github.com/paiml/claude-harness-from-zero/actions/workflows/ci.yml)

Demo repo for the Coursera course **Claude Code Harness Engineering from Zero**.

`tasks` is a tiny task tracker: `tasks add <text>`, `tasks list`, `tasks done <id>`.
Tasks live in `.tasks.json` in the current directory. The app is deliberately small;
the point of the repo is the harness around it.

## One commit per lesson

Each lesson is one commit, annotated-tagged `L01` .. `L12`, and each commit adds exactly
one harness layer on top of the last. Every tag passes its own checks (`make check`).

```
git checkout L01     # the bare repo, no harness
git checkout L12     # the full harness
git diff L05 L06     # what one layer adds
```

| Tag | Layer | Where |
|-----|-------|-------|
| L01 | Baseline app only. This is the bare repo: no harness at all. | `src/`, `tests/` |
| L02 | Project rules | `CLAUDE.md` |
| L03 | Permissions: allow, ask, deny | `.claude/settings.json` |
| L04 | Sandbox and worktree | `Makefile` target `claude-worktree`, `docs/SANDBOX.md` |
| L05 | PreToolUse hook that refuses banned commands | `.claude/hooks/` |
| L06 | Stop hook: not done until tests are green | `.claude/hooks/` |
| L07 | Coverage gate (pmat comply, 100 percent) | `scripts/coverage-gate.sh` |
| L08 | Receipts: provable contracts, no receipt means not done | `contracts/` |
| L09 | Skill: add a feature test first | `.claude/skills/add-feature-test-first/` |
| L10 | Subagent: narrow-scope reviewer | `.claude/agents/reviewer.md` |
| L11 | Measurement: refusals, reverts and rework | `scripts/measure.sh` |
| L12 | Team rollout checklist, and a lab | `TEAM-ROLLOUT.md`, `lab/` |

Run the checks with `make check`.

## Permissions (L03)

`.claude/settings.json` decides what Claude Code may do without asking:

- **allow**: `cargo build`, `cargo test`, `cargo fmt`, `cargo clippy`, `make check`
- **ask**: `git push`
- **deny**: `rm -rf`, and any edit to `tests/fixtures/` (fixtures are the ground truth the tests are judged against)

## Sandbox and worktree (L04)

`make claude-worktree NAME=try-it` runs Claude Code in a throwaway git worktree. See `docs/SANDBOX.md`.

## PreToolUse hook (L05)

Permissions are polite requests; a hook is a gate. `.claude/hooks/pretooluse-ban.sh` runs before every Bash tool call,
reads the call as JSON on stdin and exits 2 when a line of `.claude/hooks/banned.txt` matches its text
(force-push, `--no-verify`, `rm -rf`, pipe-to-shell ...). The options count in any order. It also stops a message or a
comment that names a banned command; say it in other words. The hook is a guard rail, not a sandbox: a script, a
variable or `git -C . push --force` gets round it, and the permission rules and the sandbox are the real limit.
Exit 2 blocks the call and the message goes back to Claude.
Each refusal is also appended to `.claude/refusals.log`. The test `tests/hook_pretooluse.rs` proves the refusal.

## Stop hook (L06)

`.claude/hooks/stop-tests-green.sh` runs when Claude tries to finish. If `cargo test` is red it exits 2: the stop is
refused and the failure message goes back to Claude, which has to keep working. "Done" now means "tests are green".
A caution for your own harness: a Stop hook that can never be satisfied loops forever, so keep its check fast and honest.

## Coverage gate (L07)

`make gate` runs `make check`, then `scripts/shell-lint.sh`: [bashrs](https://github.com/paiml/bashrs) reads every shell file,
an error is red, and warnings are counted. Then comes `scripts/coverage-gate.sh`: `pmat comply check` must pass and line coverage must be
exactly 100 percent. [pmat](https://github.com/paiml/paiml-mcp-agent-toolkit) is the quality toolkit that grades the code
(`pmat comply`, `pmat query --coverage-gaps`). A gate that can say no is the point: the gate script itself is tested in
`tests/gate.rs`, including the failing case.

## Install

```
cargo install --path .
```

## Usage

```
tasks add buy milk
tasks list
tasks done 1
```

## License

MIT. See `LICENSE`.

## Receipts (L08)

"No receipt, not done." `contracts/task-store-v1.yaml` states what the task store promises as a provable contract
(validated with `pv validate`). `scripts/receipt.sh` prints `RECEIPT OK` only when the contract validates, every
falsification test in it has a Rust test of that name in `tests/contract.rs`, those tests run and pass, and as many
planted faults are refused as the contract states. The Stop hook now requires the receipt as well as green tests, so
Claude cannot finish without one. `make check` runs it too.

## Lab and team rollout (L12)

`lab/` holds the lab for this course: a harness without its PreToolUse gate, a planted bad command, and a check
that passes only when you add a gate that refuses it. Read `lab/README.md`. `TEAM-ROLLOUT.md` is the checklist for
moving the harness to a team.

## Prompt lab

`prompt-lab/` holds a second lab: you write one prompt, Claude Code drafts permission rules from it, and `cargo test`
says what is missing. Read `prompt-lab/README.md`.

## Known gaps

- Tags L07 to L12 measure 98.86 percent line coverage, not 100 percent. The one line
  not run is in `Store::save`, in the serialization error path. Tag L07 has the same
  gap, so `make gate` fails at those tags. Commit L12.1 on `main` reaches 100 percent
  by routing the error mapping through one shared function. The tags themselves are
  not moved.
