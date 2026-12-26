# Lesson 2, the film: Project Rules in CLAUDE.md

Runs at tag `L02`. To type it yourself: `git checkout L02` in a fresh clone, then the lines after each `$`.

> A comment says why it is short. (`rules Claude cannot work out by reading the code`)

```console
$ grep -o 'rules Claude[^.]*' CLAUDE.md
rules Claude cannot work out by reading the code
```

> Then come the next five rules. (`thin binary`, `make check`, `functions small`)

```console
$ grep -oE 'thin.\w+|make.\w+|a.test|No..\w+...|\w+.small' CLAUDE.md
thin binary
make check
a test
No `unwrap()`
functions small
```

> Next, the size. Fourteen lines, 697 bytes. (`14 697`)

```console
$ wc -lc CLAUDE.md
 14 697 CLAUDE.md
```

> Now look at the source folder. The rules ask for a thin binary. The main file is 276 bytes. (`276 src/main.rs`)

```console
$ wc -c src/*.rs
4213 src/lib.rs
 276 src/main.rs
4489 total
```
