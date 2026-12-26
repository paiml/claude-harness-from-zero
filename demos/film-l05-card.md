# Lesson 5, a card of the film: git reset --hard

Runs at tag `L05`. To type it yourself: `git checkout L05` in a fresh clone, then the lines after each `$`.

> The film shows this call on cards, not in its terminal. The command goes to the hook as JSON. (`git reset --hard`)

```console
$ echo '{"tool_input":{"command":"git reset --hard"}}' > call.json
$ cat call.json
{"tool_input":{"command":"git reset --hard"}}
```

> A line matches. The hook writes a message to standard error. It exits with code 2. (`BLOCKED`, `exit=2`)

```console
$ sh .claude/hooks/pretooluse-ban.sh < call.json; echo "exit=$?"
BLOCKED by the PreToolUse hook: "git reset --hard" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> The hook also writes one line to a refusal log. The time. The gate. The banned text. (`pretooluse`, `git reset --hard`)

```console
$ cat .claude/refusals.log
<time>	pretooluse	git reset --hard
```
