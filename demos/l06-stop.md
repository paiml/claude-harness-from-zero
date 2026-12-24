# Lesson 6: Stop Hook (Done Means Green)

Runs at tag `L06`. To type it yourself: `git checkout L06` in a fresh clone, then the lines after each `$`.

> Here is the stop hook in the terminal. The script is short, and its last line is exit two. (`lines=16`, `last: exit 2`)

```console
$ cat .claude/hooks/stop-tests-green.sh
#!/bin/sh
# Stop hook: Claude may not say "done" while the tests are red.
#
# Claude Code runs this when Claude tries to finish its turn. Exit code 2 refuses the stop
# and sends stderr back to Claude, which then has to keep working. Exit 0 lets it stop.
# STOP_TEST_CMD is the test command (default: cargo test); tests override it.
log=${CLAUDE_REFUSAL_LOG:-.claude/refusals.log}
cmd=${STOP_TEST_CMD:-cargo test --quiet}
cat > /dev/null

if sh -c "$cmd" > /dev/null 2>&1; then
  exit 0
fi
printf 'BLOCKED by the Stop hook: "%s" is not green. Fix the failing tests before you say you are done.\n' "$cmd" >&2
printf '%s\tstop\t%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$cmd" >> "$log"
exit 2
$ echo "lines=$(grep -c '' .claude/hooks/stop-tests-green.sh)"
lines=16
$ echo "last: $(tail -n 1 .claude/hooks/stop-tests-green.sh)"
last: exit 2
```

> Now look at the test command. It is set to false, a command that always fails. So the hook blocks with exit code two, and it says why. (`BLOCKED`, `"false" is not green`, `exit=2`)

```console
$ export STOP_TEST_CMD=false
$ sh .claude/hooks/stop-tests-green.sh < /dev/null; echo "exit=$?"
BLOCKED by the Stop hook: "false" is not green. Fix the failing tests before you say you are done.
exit=2
```

> The refusal goes into the log. (`stop`)

```console
$ cat .claude/refusals.log
<time>	stop	false
```

> Then the command is set to true. The hook stays quiet. Exit code zero. You can check this gate without breaking your own tests. (`exit=0`)

```console
$ export STOP_TEST_CMD=true
$ sh .claude/hooks/stop-tests-green.sh < /dev/null; echo "exit=$?"
exit=0
```
