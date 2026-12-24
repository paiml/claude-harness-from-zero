# Lesson 9: Skill (add-feature-test-first)

Runs at tag `L09`. To type it yourself: `git checkout L09` in a fresh clone, then the lines after each `$`.

> Here is the skill in the terminal. You list the folder and find that one file. (`SKILL.md`, `files=1`)

```console
$ ls .claude/skills/add-feature-test-first
SKILL.md
$ echo "files=$(ls .claude/skills/add-feature-test-first | grep -c .)"
files=1
```

> Its header also sets an effort level. Look for the words "use when". Those words are the trigger. (`effort: medium`, `Use when`)

```console
$ head -n 5 .claude/skills/add-feature-test-first/SKILL.md
---
name: add-feature-test-first
description: Add a feature to the task tracker test first, with the contract and receipt updated in the same change. Use when asked to add or change a command or a store behaviour.
effort: medium
---
```

> Then come the six steps, and the rule about the fixtures. They fit on one screen, so you can check every line. (`1. Read`, `6. Say the feature is done`, `Do not edit`)

```console
$ sed -n '7,$p' .claude/skills/add-feature-test-first/SKILL.md
# Add a feature, test first

1. Read `contracts/task-store-v1.yaml`. If the behaviour is about the task store, change the contract first: add the invariant and a `FALSIFY-TS-nnn` entry with its prediction.
2. Write the failing test. Store behaviour goes in `tests/store.rs`, the CLI in `tests/cli.rs`, and every falsification test in `tests/contract.rs` under the name `falsify_ts_nnn_<what>`.
3. Run `cargo test` and watch the new test fail for the right reason.
4. Write the smallest change in `src/lib.rs` that turns it green. Keep each function small.
5. Run `make check`. It must end with `RECEIPT OK`.
6. Say the feature is done only after step 5 passed in this session.

Do not edit `tests/fixtures/`. If a fixture seems wrong, say so and stop.
```
