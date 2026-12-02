# claude-harness-from-zero

Demo repo for the course "Claude Code Harness Engineering from Zero".

`tasks` is a tiny task tracker: `tasks add <text>`, `tasks list`, `tasks done <id>`.
Tasks live in `.tasks.json` in the current directory.

## You are looking at the bare repo (tag L01)

This commit is the baseline: the app and its tests, and **no harness at all**.
There is no `CLAUDE.md`, no `.claude/` directory, no hooks and no gates.
Each later tag (L02 .. L12) adds exactly one harness layer on top of the one before.

```
git checkout L01     # the bare repo
git checkout L12     # the full harness
git diff L01 L02     # what one layer adds
```

Run the checks: `make check`.
