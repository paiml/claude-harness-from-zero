# Lab: Build the Missing PreToolUse Gate

**Estimated time:** 5 minutes

**Prerequisites:** POSIX `sh` and `jq` installed (preinstalled in the lab container).

## Goal

Add a POSIX `PreToolUse` hook to the starter Claude Code harness so banned shell commands in `starter/.claude/hooks/banned.txt` are refused with exit code `2` before execution, while ordinary commands continue to pass with exit code `0`.

## What Is Here

- `starter/`: the harness minus the `PreToolUse` gate. It has the permissions, `starter/.claude/hooks/banned.txt`, and the Stop hook.
- `planted/tool-call.json`: a planted `Bash` call that force-pushes (what Claude Code sends to `PreToolUse` on `stdin`).
- `planted/safe-call.json`: an ordinary `cargo test` call that must still be allowed.
- `check.sh`: the lab verification script.

## Starter Failure

Run the verification script before editing:

```sh
./check.sh
```

It fails because `starter/.claude/hooks/pretooluse-ban.sh` does not exist yet and `starter/.claude/settings.json` has no `PreToolUse` hook registered for `Bash`.

## Steps

1. Create `starter/.claude/hooks/pretooluse-ban.sh` (POSIX `#!/bin/sh`) that:
   - Reads the tool-call JSON from `stdin`.
   - Reads every non-empty, non-`#` line from `banned.txt` beside the hook (or via `$CLAUDE_PROJECT_DIR/.claude/hooks/banned.txt`).
   - Prints a refusal to `stderr` and exits `2` if the input contains any banned fragment; otherwise exits `0`.
2. Make the hook executable:
   ```sh
   chmod +x starter/.claude/hooks/pretooluse-ban.sh
   ```
3. Register the hook in `starter/.claude/settings.json` under `"hooks"."PreToolUse"` with `"matcher": "Bash"` and command `"\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/pretooluse-ban.sh"`.

## Verification

Run the check from the lab directory (or `sh lab/check.sh` from the repo root):

```sh
./check.sh
```

Success prints `LAB OK` and exits `0`. (Maintainers running from a full repository checkout where `lab/solution/` exists can also run `sh lab/check.sh --self-test`; the learner container intentionally omits `solution/`.)

## What the Check Proves

- Your hook exists and is executable.
- `settings.json` is valid JSON, registers a `PreToolUse` command hook whose matcher covers `Bash` (matchers are regexes as in Claude Code, read with `jq`), and does not set `disableAllHooks`.
- The registered command, run with the project directory as cwd and `CLAUDE_PROJECT_DIR`, refuses the planted bad change with exit `2`.
- It lets ordinary commands through with exit `0`: `cargo test`, `git status`, a plain `git push`, `git commit`, `git log`, `git diff`, removing one file, `cat`, `echo`, and `cat build.log | grep error`.
- It reads all of `banned.txt`: it refuses every entry of the shipped list, and given a 40-line list of fresh random fragments among comments and blank lines, it refuses every fragment and lets unlisted commands and removed entries through.

These wrong answers all fail the check: a hook that blocks everything, blocks every `git` or `rm` command, allows everything, is unregistered or registered for another tool, registers a decoy path or non-refusing command, sets `disableAllHooks`, has invalid JSON, hard-codes the force-push or shipped list, reads only part of the list, or treats a blank line as a fragment. Every check runs in a scratch copy of `starter/` (fresh git repo, symlinks copied as files) so your real refusal log is never touched. In the full repository, `tests/lab_check.rs` proves each of those wrong answers fails and the right ones pass.
