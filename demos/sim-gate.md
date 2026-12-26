# Simulation: One Line Matches

Runs at tag `L05`. To type it yourself: `git checkout L05` in a fresh clone, then the lines after each `$`.

> A small file plays the part of Claude Code. It hands a command to the hook and shows the exit code. (`try.sh`)

```console
$ echo 'echo "{\"tool_input\":{\"command\":\"$1\"}}" | sh .claude/hooks/pretooluse-ban.sh; echo "exit=$?"' > try.sh
$ ls try.sh
try.sh
```

> The hook checks each line in turn. (`git push --force`)

```console
$ grep -v '^#' .claude/hooks/banned.txt
git push --force
git push -f
git reset --hard
--no-verify
rm -rf
| sh
| bash
```

> A line matches. The hook writes a message to standard error. It exits with code 2. (`BLOCKED`, `exit=2`)

```console
$ sh try.sh 'git push --force'
BLOCKED by the PreToolUse hook: "git push --force" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> The agent picks another way. (`exit=0`)

```console
$ sh try.sh 'git push origin main'
exit=0
```

> The agent tries to force push. The hook refuses. (`BLOCKED`, `exit=2`)

```console
$ sh try.sh 'git push --force'
BLOCKED by the PreToolUse hook: "git push --force" is banned here (see .claude/hooks/banned.txt).
exit=2
```

> It runs the same check on every call. (`exit=0`)

```console
$ sh try.sh 'cargo test'
exit=0
```

> The hook also writes one line to a refusal log. The time. The gate. The banned text. (`pretooluse`, `git push --force`)

```console
$ cat .claude/refusals.log
<time>	pretooluse	git push --force
<time>	pretooluse	git push --force
```
