# Lesson 11, the film: Measuring Harness Impact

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

> Now you hand the hook a force push. It blocks the command, with exit code two. The film types into one Bash window. Here each line is a Bash of its own, so it starts with the variable that the film typed before. (`BLOCKED by the PreToolUse hook`, `exit=2`)

```console
$ bash -c 'CALL='\''{"tool_input":{"command":"git push --force"}}'\''; sh .claude/hooks/pretooluse-ban.sh <<< "$CALL" |& cut -d: -f1; echo "exit=${PIPESTATUS[0]}"'
BLOCKED by the PreToolUse hook
exit=2
```

> The log now holds one line. (`pretooluse`, `git push --force`)

```console
$ cut -f2- .claude/refusals.log
pretooluse	git push --force
```

> You run the same script again. Refusals go from zero to one. (`refusals=1`)

```console
$ sh scripts/measure.sh
refusals=1
pretooluse=1
stop=0
commits=12
reverts=0
rework=0
```

> Last come the commit subjects, where a revert or a fix would show. (`L11: measurement script for refusals, reverts and rework`)

```console
$ git log --format=%s -1
L11: measurement script for refusals, reverts and rework
```
