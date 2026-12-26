# Lesson 5, the film: PreToolUse Hook Gate

Runs at tag `L05`. To type it yourself: `git checkout L05` in a fresh clone, then the lines after each `$`.

> First, the banned list. It holds seven short pieces of text. The film types into one Bash window. Here each line is a Bash of its own, so it starts with the variables that the film typed before. (`7`, `rm -rf`)

```console
$ bash -c 'B=.claude/hooks/banned.txt; grep -vc '\''#'\'' $B; tail -3 $B'
7
rm -rf
| sh
| bash
```

> Then you write a fake call, a force push. You pipe it into the script. Look at the answer. Blocked, exit code two, and the message names the list. (`BLOCKED`, `.claude/hooks/banned.txt`, `exit=2`)

```console
$ bash -c 'CALL='\''{"tool_input":{"command":"git push --force"}}'\''; H=.claude/hooks/pretooluse-ban.sh; sh $H <<<"$CALL" |& grep -oE '\''^BLOCKED|\S*txt'\''; echo "exit=${PIPESTATUS[0]}"'
BLOCKED
.claude/hooks/banned.txt
exit=2
```

> The log holds one line. (`git push --force`)

```console
$ cut -f3 .claude/refusals.log
git push --force
```

> Then comes a safe call, cargo test. No message, exit code zero. (`exit=0`)

```console
$ bash -c 'H=.claude/hooks/pretooluse-ban.sh; sh $H <<<'\''{"tool_input":{"command":"cargo test"}}'\''; echo "exit=$?"'
exit=0
```
