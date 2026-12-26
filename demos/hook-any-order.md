# The Hook Reads Options in Any Order

Runs at this commit. To type it yourself: make a fresh clone, then the lines after each `$`.

> A small file plays the part of Claude Code. It hands a command to the hook and shows the exit code. (`try.sh`)

```console
$ echo 'jq -n --arg c "$1" "{tool_input: {command: \$c}}" | sh .claude/hooks/pretooluse-ban.sh; echo "exit=$?"' > try.sh
$ ls try.sh
try.sh
```

> The list bans a force push. The option may stand at the end, the hook still finds it. (`BLOCKED`, `exit=2`)

```console
$ sh try.sh 'git push origin main --force'
BLOCKED by the PreToolUse hook: "git push --force" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> A plus sign before the branch forces the push too. (`git push --force`, `exit=2`)

```console
$ sh try.sh 'git push origin +main'
BLOCKED by the PreToolUse hook: "git push --force" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> The same options in another order, or one by one. Refused. (`rm -rf`, `exit=2`)

```console
$ sh try.sh 'rm -fr target'
BLOCKED by the PreToolUse hook: "rm -rf" is banned here (see .claude/hooks/banned.txt).
exit=2
$ sh try.sh 'rm -r -f target'
BLOCKED by the PreToolUse hook: "rm -rf" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> A normal push and a normal delete go through. (`exit=0`)

```console
$ sh try.sh 'git push origin main'
exit=0
$ sh try.sh 'rm notes.txt'
exit=0
```

> The safe way to force a push goes through as well. It stops when somebody else has pushed. (`exit=0`)

```console
$ sh try.sh 'git push --force-with-lease'
exit=0
```

> The hook reads the whole text. So it also stops a message that names a banned command. Say it in other words. (`BLOCKED`, `exit=0`)

```console
$ sh try.sh 'git commit -m "Say why rm -rf is banned"'
BLOCKED by the PreToolUse hook: "rm -rf" is banned here (see .claude/hooks/banned.txt).
exit=2
$ sh try.sh 'git commit -m "Say why a forced delete is banned"'
exit=0
```

> A call that the hook cannot read is refused, because it could hold anything. (`cannot read the call`, `exit=2`)

```console
$ echo '{"tool_input":{"com' | sh .claude/hooks/pretooluse-ban.sh; echo "exit=$?"
BLOCKED by the PreToolUse hook: it cannot read the call, so it lets nothing through.
exit=2
```

> The log names the line of the list, once for each refused call. (`git push --force`, `rm -rf`)

```console
$ cat .claude/refusals.log
<time>	pretooluse	git push --force
<time>	pretooluse	git push --force
<time>	pretooluse	rm -rf
<time>	pretooluse	rm -rf
<time>	pretooluse	rm -rf
```
