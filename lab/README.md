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
   from stdin, and for each line of `banned.txt` that is not empty and not a `#` comment, if the call contains that text,
   print a refusal to stderr and exit 2. Otherwise exit 0. The L05 hook in the main repo is one
   answer, but write your own.
2. Make it executable (`chmod +x`).
3. Register it in `starter/.claude/settings.json` under `"hooks"` as a `"PreToolUse"` entry
   with `"matcher": "Bash"`, the same shape as the `"Stop"` entry.
4. Run `sh lab/check.sh` from the repo root. It must print `LAB OK`.

## What the check proves

- your hook exists and is executable;
- `settings.json` registers a `PreToolUse` command hook whose matcher covers `Bash`, and does
  not set `disableAllHooks` (the check reads the JSON with `jq`; matchers are regexes, as in
  Claude Code);
- the command you REGISTERED, run the way Claude Code runs it (your project directory as the
  working directory and `CLAUDE_PROJECT_DIR`), refuses the planted bad change with exit 2;
- it lets ordinary commands through with exit 0: `cargo test`, `git status`, a plain
  `git push`, `git commit`, `git log`, `git diff`, removing one file, `cat`, `echo`, and a
  pipe into `grep`;
- it reads ALL of `banned.txt`: it refuses every entry of the shipped list, and given a
  40-line list of fresh random fragments among comments and blank lines, it refuses every
  fragment and lets the force-push through.

These fail the check: a hook that blocks everything, one that blocks every `git` or `rm`
command, one that allows everything, one that is not registered, one registered for another
tool, a registered command that only names the hook or runs a file that does not refuse,
`disableAllHooks` (set to anything but `false`), invalid JSON, a hook that hard-codes the
force-push or the shipped list, one that reads only part of the list, and one that treats a
blank line as a fragment. The check runs everything in a scratch copy of the starter (a fresh git
repository, symlinks copied as files), so it never writes outside it, your real refusal log
included. `tests/lab_check.rs` proves each of those wrong answers fails and the right ones
pass. You need `jq` installed.
