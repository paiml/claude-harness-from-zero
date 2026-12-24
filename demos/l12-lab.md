# Lesson 12: Team Rollout Checklist and Lab

Runs at tag `L12`. To type it yourself: `git checkout L12` in a fresh clone, then the lines after each `$`.

> Here is the repo in the terminal. First come the five rollout headings. (`Before the first session`, `Hooks and gates`, `People`, `Measure after two weeks`, `Stop rules`)

```console
$ grep '^## ' TEAM-ROLLOUT.md
## Before the first session
## Hooks and gates
## People
## Measure after two weeks
## Stop rules
```

> Then two planted calls: a force push and cargo test. (`git push --force origin main`, `cargo test`)

```console
$ cat lab/planted/tool-call.json lab/planted/safe-call.json
{"tool_name":"Bash","tool_input":{"command":"git push --force origin main"}}
{"tool_name":"Bash","tool_input":{"command":"cargo test"}}
```

> You run the check on the starter. It fails, because the hook is not there. (`LAB FAIL: no executable hook`, `exit=1`)

```console
$ sh lab/check.sh; echo "exit=$?"
LAB FAIL: no executable hook at lab/starter/.claude/hooks/pretooluse-ban.sh
exit=1
```

> Now you copy in a finished hook and its settings. You run the same check again. This time it says LAB OK. The force push is refused, and ordinary commands go through. The check fails without the hook, and passes with it. (`LAB OK`, `refuses the planted bad change`, `lets ordinary commands through`, `exit=0`)

```console
$ cp .claude/hooks/pretooluse-ban.sh lab/starter/.claude/hooks/
$ cp .claude/settings.json lab/starter/.claude/
$ sh lab/check.sh; echo "exit=$?"
LAB OK: your PreToolUse hook refuses the planted bad change and lets ordinary commands through
exit=0
```
