# Lesson 2: Project Rules in CLAUDE.md

Runs at tag `L02`. To type it yourself: `git checkout L02` in a fresh clone, then the lines after each `$`.

> Here is the rules file in the terminal. A comment says why it is short. Then come the five rules. (`Why this file is short`, `Keep functions small`)

```console
$ cat CLAUDE.md
# tasks: project rules for Claude Code

<!--
Why this file is short: Claude Code reads CLAUDE.md into context at the start of
every session, so every line costs tokens on every turn, forever. Keep only the
rules Claude cannot work out by reading the code. Detail belongs in the code,
the tests and the skills, which load on demand.
-->

- This is a Rust library (`src/lib.rs`) with a thin binary (`src/main.rs`). Put logic in the library.
- Build and verify with `make check` (fmt, clippy, tests). Run it before saying a task is done.
- Every change comes with a test. Tests live in `tests/`.
- No `unwrap()` in `src/`. Return `tasks::Error`.
- Keep functions small; the quality tools grade them.
```

> Next, the size: fourteen lines, six hundred ninety-seven bytes. (`14 697 CLAUDE.md`)

```console
$ echo $(wc -l -c CLAUDE.md)
14 697 CLAUDE.md
```

> Now look at the source folder. The rules ask for a thin binary. The main file is two hundred seventy-six bytes. The rule is short, and the code follows it. (`main.rs`, `276 src/main.rs`)

```console
$ ls src
lib.rs
main.rs
$ echo $(wc -c src/main.rs)
276 src/main.rs
```
