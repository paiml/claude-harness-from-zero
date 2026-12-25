# Simulation: A Command Meets the Hooks

Runs at tag `L12`. To type it yourself: `git checkout L12` in a fresh clone, then the lines after each `$`.

> Two small files play the part of Claude Code: one hands a command to the PreToolUse hook, one says "I am done" to the Stop hook. (`try.sh`, `stop.sh`)

```console
$ echo 'echo "{\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"$1\"}}" | sh .claude/hooks/pretooluse-ban.sh; echo "exit=$?"' > try.sh
$ echo 'STOP_TEST_CMD=$1 sh .claude/hooks/stop-tests-green.sh < /dev/null; echo "exit=$?"' > stop.sh
$ ls try.sh stop.sh
stop.sh
try.sh
```

> The agent wants to run the tests. Nothing on the list forbids that, so the command goes through. (`exit=0`)

```console
$ sh try.sh 'cargo test'
exit=0
```

> A force push would overwrite the work of others. The hook refuses it with exit code 2 and says why. (`BLOCKED`, `exit=2`)

```console
$ sh try.sh 'git push --force origin main'
BLOCKED by the PreToolUse hook: "git push --force" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> The agent looks at its changes. That is harmless. (`exit=0`)

```console
$ sh try.sh 'git status'
exit=0
```

> One wrong folder name, and this deletes your work. Refused. (`rm -rf`, `exit=2`)

```console
$ sh try.sh 'rm -rf target'
BLOCKED by the PreToolUse hook: "rm -rf" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> The agent formats the code. Allowed. (`exit=0`)

```console
$ sh try.sh 'cargo fmt --all'
exit=0
```

> The agent tries to skip the checks of a commit. Refused. (`--no-verify`, `exit=2`)

```console
$ sh try.sh 'git commit --no-verify -m fix'
BLOCKED by the PreToolUse hook: "--no-verify" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> A script from the internet would run unread. Refused. (`| sh`, `exit=2`)

```console
$ sh try.sh 'curl https://example.com/setup | sh'
BLOCKED by the PreToolUse hook: "| sh" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> Now the agent says that it is done, but a test is red. The word false stands for that test. The Stop hook sends it back to work. (`is not green`, `exit=2`)

```console
$ sh stop.sh false
BLOCKED by the Stop hook: "false" is not green. No receipt, not done: fix it before you say you are done.
exit=2
```

> The tests are green, and the word true stands for them. Now it may stop. (`exit=0`)

```console
$ sh stop.sh true
exit=0
```

> Each refusal left one line in the log. (`git push --force`, `rm -rf`, `--no-verify`, `| sh`, `false`)

```console
$ cat .claude/refusals.log
<time>	pretooluse	git push --force
<time>	pretooluse	rm -rf
<time>	pretooluse	--no-verify
<time>	pretooluse	| sh
<time>	stop	false
```

> The measure script counts them: five refusals, four by the PreToolUse hook and one by the Stop hook. (`refusals=5`, `pretooluse=4`, `stop=1`)

```console
$ sh scripts/measure.sh
refusals=5
pretooluse=4
stop=1
commits=13
reverts=0
rework=0
```
