# Lesson 6, the film: Stop Hook (Done Means Green)

Runs at tag `L06`. To type it yourself: `git checkout L06` in a fresh clone, then the lines after each `$`.

> The script is short, and its last line is exit 2. The film types into one Bash window. Here each line is a Bash of its own, so it starts with the variables that the film typed before. (`16`, `exit 2`)

```console
$ bash -c 'S=.claude/hooks/stop-tests-green.sh; wc -l $S'
16 .claude/hooks/stop-tests-green.sh
$ bash -c 'S=.claude/hooks/stop-tests-green.sh; tail -n 1 $S'
exit 2
```

> It is set to false, a command that always fails. So the hook blocks with exit code 2, and it says why. (`exit=2`, `BLOCKED`, `is not green`)

```console
$ bash -c 'S=.claude/hooks/stop-tests-green.sh; export STOP_TEST_CMD=false; sh $S <<<'\'''\'' 2>err.txt; echo "exit=$?"'
exit=2
$ grep -oE '^BLOCKED|"false.*green' err.txt
BLOCKED
"false" is not green
```

> The refusal goes into the log. (`stop`, `false`)

```console
$ cut -f2- .claude/refusals.log
stop	false
```

> Then the command is set to true. The hook stays quiet. Exit code 0. (`exit=0`)

```console
$ bash -c 'S=.claude/hooks/stop-tests-green.sh; export STOP_TEST_CMD=true; sh $S <<<'\'''\''; echo "exit=$?"'
exit=0
```
