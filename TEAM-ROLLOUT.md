# Rolling the harness out to a team

Use this checklist when you move the harness from one repo to a team. Tick each line
only when you have seen it happen, not when you believe it will.

## Before the first session

- [ ] `CLAUDE.md` is short (under about 40 lines). Every line costs context on every turn.
- [ ] `.claude/settings.json` allows the build and test commands your team runs, and asks for `git push`.
- [ ] Banned commands are listed in `.claude/hooks/banned.txt`, one command per line, without a regex.
- [ ] `make check` runs fmt, clippy and tests, and passes on a clean clone.
- [ ] `scripts/receipt.sh` (or your equivalent) prints a receipt line, and CI runs it.

## Hooks and gates

- [ ] The PreToolUse hook refuses a banned command, and a test proves the refusal (`sh lab/check.sh` style).
- [ ] The Stop hook refuses "done" while tests are red. Every refusal is written to a log.
- [ ] A coverage or quality gate is named, has an owner, and is in CI. A red gate blocks a merge.

## People

- [ ] Each person runs `make claude-worktree NAME=...` for experiments, so a bad session cannot touch their checkout.
- [ ] A pilot of two or three people runs for one week before the rest join.
- [ ] Each person has done the lab once (`lab/README.md`).

## Measure after two weeks

- [ ] `sh scripts/measure.sh` ran on each pilot checkout. Record refusals, reverts and rework.
- [ ] Refusals fall over time, or each one leads to a rule change. A refusal nobody reads is noise.
- [ ] Reverts and rework did not rise. If they did, the harness is slowing people down: remove the rule that causes it.

## Stop rules

- [ ] Any hook that blocks legitimate work for more than a day is fixed or removed the same day.
- [ ] No secret, host name or internal ticket text goes into a shared CLAUDE.md, skill or hook.
