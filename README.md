# claude-harness-from-zero

Demo repo for the Coursera course **Claude Code Harness Engineering from Zero**.

`tasks` is a tiny task tracker: `tasks add <text>`, `tasks list`, `tasks done <id>`.
Tasks live in `.tasks.json` in the current directory. The app is deliberately small;
the point of the repo is the harness around it.

## One commit per lesson

Each lesson is one commit, annotated-tagged `L01` .. `L12`, and each commit adds exactly
one harness layer on top of the last. Every tag passes its own checks (`make check`).

```
git checkout L01     # the bare repo, no harness
git checkout L12     # the full harness
git diff L05 L06     # what one layer adds
```

| Tag | Layer | Where |
|-----|-------|-------|
| L01 | Baseline app only. This is the bare repo: no harness at all. | `src/`, `tests/` |
| L02 | Project rules | `CLAUDE.md` |

Run the checks with `make check`.
