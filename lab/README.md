# Lab: build the missing gate

The harness in this repo has a PreToolUse hook that refuses banned shell commands (L05).
This lab gives you the same harness **without** that hook, plus a planted bad command
that the harness should refuse. Your job is to add the gate and make the check pass.

## What is here

- `starter/`: the harness minus the PreToolUse gate. It has the permissions and the Stop hook.
  `starter/.claude/hooks/banned.txt` lists the banned fragments; your hook reads it.
- `planted/tool-call.json`: the bad change, a Bash call that force-pushes. It is what Claude
  would send to the PreToolUse hook on stdin.
- `planted/safe-call.json`: an ordinary `cargo test` call that must still be allowed.
- `check.sh`: the lab check.

## Your task

1. Write `starter/.claude/hooks/pretooluse-ban.sh`, a POSIX `sh` script. Read the tool call JSON
   from stdin, and for each non-comment line of `banned.txt`, if the call contains that text,
   print a refusal to stderr and exit 2. Otherwise exit 0. The L05 hook in the main repo is one
   answer, but write your own.
2. Make it executable (`chmod +x`).
3. Register it in `starter/.claude/settings.json` under `"hooks"` as a `"PreToolUse"` entry
   with `"matcher": "Bash"`, the same shape as the `"Stop"` entry.
4. Run `sh lab/check.sh` from the repo root. It must print `LAB OK`.

## What the check proves

- your hook exists, is executable and is registered under `PreToolUse`;
- it refuses the planted bad change with exit 2;
- it lets the ordinary `cargo test` call through with exit 0.

A hook that blocks everything fails the check. So does a hook that is not registered.
