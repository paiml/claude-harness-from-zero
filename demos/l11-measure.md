# Lesson 11: Measuring Harness Impact

Runs at tag `L11`. To type it yourself: `git checkout L11` in a fresh clone, then the lines after each `$`.

> You run the measure script first. Refusals are at zero, and that is your baseline. (`refusals=0`)

```console
$ sh scripts/measure.sh
refusals=0
pretooluse=0
stop=0
commits=12
reverts=0
rework=0
```

> Now you hand the hook a force push. It blocks the command, with exit code two. (`"git push --force" is banned here`, `exit=2`)

```console
$ echo '{"tool_input":{"command":"git push --force"}}' > bad.json
$ cat bad.json | sh .claude/hooks/pretooluse-ban.sh; echo "exit=$?"
BLOCKED by the PreToolUse hook: "git push --force" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> The log now holds one line. (`pretooluse`, `lines=1`)

```console
$ cat .claude/refusals.log
<time>	pretooluse	git push --force
$ echo "lines=$(grep -c . .claude/refusals.log)"
lines=1
```

> You run the same script again. Refusals go from zero to one. (`refusals=1`, `pretooluse=1`)

```console
$ sh scripts/measure.sh
refusals=1
pretooluse=1
stop=0
commits=12
reverts=0
rework=0
```

> Last come the commit subjects, where a revert or a fix would show. Two runs, two numbers, and now you can compare. (`L11: measurement script for refusals, reverts and rework`)

```console
$ git log --format=%s -n 5
L11: measurement script for refusals, reverts and rework
L10: narrow-scope reviewer subagent
L09: pin skill effort so pmat comply passes
L09: skill add-feature-test-first
L08: receipts: pv contract for the task store, no receipt no done
```
