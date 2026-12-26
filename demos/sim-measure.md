# Simulation: Six Numbers from Two Sources

Runs at tag `L11`. To type it yourself: `git checkout L11` in a fresh clone, then the lines after each `$`.

> The numbers here are an example. The test of the script uses the same one: four commits and three refusals. (`fix store`, `rework cli`)

```console
$ sed -n '/"add store",/,/"rework cli",/p' tests/measure.rs | head -n 4
        "add store",
        "fix store",
        "Revert \"fix store\"",
        "rework cli",
$ mkdir -p example/.claude; git init -q example
```

> Every refusal writes one line: time, stage, detail. Two banned commands and one stop on red tests make three lines. A small script stands for the red tests. (`pretooluse`, `stop`)

```console
$ echo 'exit 1' > example/red-tests.sh
$ (cd example; echo '{"tool_input":{"command":"rm -rf"}}' | sh ../.claude/hooks/pretooluse-ban.sh 2> said.txt; echo "exit=$?")
exit=2
$ sleep 4; (cd example; echo '{}' | STOP_TEST_CMD='sh red-tests.sh' sh ../.claude/hooks/stop-tests-green.sh 2> said.txt; echo "exit=$?")
exit=2
$ sleep 5; (cd example; echo '{"tool_input":{"command":"git push --force"}}' | sh ../.claude/hooks/pretooluse-ban.sh 2> said.txt; echo "exit=$?")
exit=2
$ cat example/.claude/refusals.log
<time>	pretooluse	rm -rf
<time>	stop	sh red-tests.sh
<time>	pretooluse	git push --force
```

> Reverts and rework come from commit subjects. (`Revert "fix store"`)

```console
$ echo 'git -c commit.gpgsign=false -c user.name=example -c user.email=example@example.invalid commit -q --allow-empty -m "$1"' > example/save.sh
$ (cd example; sh save.sh 'add store'; sh save.sh 'fix store'; sh save.sh 'Revert "fix store"'; sh save.sh 'rework cli')
$ git -C example log --reverse --format=%s
add store
fix store
Revert "fix store"
rework cli
```

> The script counts each stage. Refusals is the sum. (`refusals=3`, `reverts=1`, `rework=2`)

```console
$ (cd example; sh ../scripts/measure.sh)
refusals=3
pretooluse=2
stop=1
commits=4
reverts=1
rework=2
```
