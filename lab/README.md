# Lab: Build the Missing PreToolUse Gate

**Estimated time:** 5 minutes

## Goal

Add a POSIX `PreToolUse` hook to the starter Claude Code harness so banned shell commands in `starter/.claude/hooks/banned.txt` are refused with exit code `2` before execution, while ordinary commands continue to pass with exit code `0`.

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

Success prints `LAB OK` and exits `0`.
