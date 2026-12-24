# Lesson 5: PreToolUse Hook Gate

Runs at tag `L05`. To type it yourself: `git checkout L05` in a fresh clone, then the lines after each `$`.

> Now test the hook by hand, in the terminal. First, the banned list. It holds seven short pieces of text. (`git push --force`, `pieces=7`)

```console
$ cat .claude/hooks/banned.txt
# One banned fragment per line (fixed text, not a regex). Lines starting with # are comments.
git push --force
git push -f
git reset --hard
--no-verify
rm -rf
| sh
| bash
$ echo "pieces=$(grep -vc '^#' .claude/hooks/banned.txt)"
pieces=7
```

> Then you write a fake call, a force push. You pipe it into the script. Look at the answer. Blocked, exit code two, and the message names the list. (`BLOCKED`, `.claude/hooks/banned.txt`, `exit=2`)

```console
$ echo '{"tool_input":{"command":"git push --force"}}' > bad.json
$ cat bad.json | sh .claude/hooks/pretooluse-ban.sh; echo "exit=$?"
BLOCKED by the PreToolUse hook: "git push --force" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> The log holds one line. (`pretooluse`, `lines=1`)

```console
$ cat .claude/refusals.log
<time>	pretooluse	git push --force
$ echo "lines=$(grep -c . .claude/refusals.log)"
lines=1
```

> Then comes a safe call, cargo test. No message, exit code zero. A gate needs both tests: one refusal, one pass. (`exit=0`)

```console
$ echo '{"tool_input":{"command":"cargo test"}}' > safe.json
$ cat safe.json | sh .claude/hooks/pretooluse-ban.sh; echo "exit=$?"
exit=0
```
