# Lesson 1, the film: What a Harness Is

Runs at tag `L12`. To type it yourself: `git checkout L12` in a fresh clone, then the lines after each `$`.

> First, it's bare, with no agent files. (`0`)

```console
$ git ls-tree -r --name-only c6eaae7 | grep -ic claude
0
```

> Then Git compares it with the full harness. 37 files change. Only 10 lines are deleted. (`37 files changed`, `10 deletions`)

```console
$ git diff --shortstat c6eaae7 a1528c5
 37 files changed, 1101 insertions(+), 10 deletions(-)
```

> Last, one layer alone. This hook is 16 lines. Its test is 48. (`16`, `48`)

```console
$ git diff --numstat b5199d8 023d4ee .claude/hooks tests
16	0	.claude/hooks/stop-tests-green.sh
48	0	tests/hook_stop.rs
```
