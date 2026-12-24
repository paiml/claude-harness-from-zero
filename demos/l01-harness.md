# Lesson 1: What a Harness Is

Runs at tag `L01`. To type it yourself: `git checkout L01` in a fresh clone, then the lines after each `$`.

> Now look at the project in the terminal. First, it is bare, with no agent files. (`Cargo.toml`, `src`, `tests`)

```console
$ LC_ALL=C ls -A
.git
.gitignore
Cargo.lock
Cargo.toml
LICENSE
Makefile
README.md
src
tests
```

> Then Git compares it with the full harness. Thirty-seven files change. Only ten lines are deleted. (`37 files changed`, `10 deletions`)

```console
$ git diff --shortstat L01 L12
 37 files changed, 1101 insertions(+), 10 deletions(-)
```

> Last, one layer alone. The hook is sixteen lines. Its test is forty-eight. The layer brings its own proof. (`| 16`, `| 48`, `4 files changed`)

```console
$ git diff --stat=80 L05 L06
 .claude/hooks/stop-tests-green.sh | 16 +++++++++++++
 .claude/settings.json             | 10 ++++++++
 README.md                         |  7 ++++++
 tests/hook_stop.rs                | 48 +++++++++++++++++++++++++++++++++++++++
 4 files changed, 81 insertions(+)
```
