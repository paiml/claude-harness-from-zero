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
- The quality gate is `pmat comply`; `make gate` runs it with the 100 percent coverage check. Run it before a pull request.
- Behaviour of the task store is stated in `contracts/task-store-v1.yaml`. Change the contract first, then the code. No receipt, not done: `sh scripts/receipt.sh` must print RECEIPT OK.
