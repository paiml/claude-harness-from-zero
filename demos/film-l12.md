# Lesson 12, the film: Team Rollout Checklist and Lab

Runs at tag `L12`. To type it yourself: `git checkout L12` in a fresh clone, then the lines after each `$`.

> First come the five rollout headings. (`Before`, `Hooks`, `People`, `Measure`, `Stop`)

```console
$ awk '/^## /{print $2}' TEAM-ROLLOUT.md
Before
Hooks
People
Measure
Stop
```

> Then two planted calls, a force push and cargo test. The film types into Bash, so some lines here start with it. (`git push --force`, `cargo test`)

```console
$ bash -c 'cut -c34- lab/planted/{tool,safe}-call.json'
{"command":"git push --force origin main"}}
{"command":"cargo test"}}
```

> You run the check on the starter. It fails because the hook is not there. (`LAB FAIL: no executable hook`)

```console
$ bash -c 'sh lab/check.sh |& cut -c1-28'
LAB FAIL: no executable hook
```

> Now you copy in a finished hook and its settings. You run the same check again. This time it says LAB OK. (`LAB OK`)

```console
$ cp .claude/hooks/pretooluse-ban.sh lab/starter/.claude/hooks/
$ cp .claude/settings.json lab/starter/.claude/
$ bash -c 'sh lab/check.sh |& cut -c1-28'
LAB OK: your PreToolUse hook
```
