# Lesson 4, the film: Sandbox and Git Worktree

Runs at tag `L04`. To type it yourself: `git checkout L04` in a fresh clone, then the lines after each `$`.

> Here is a worktree in the terminal. The film works in the folder /demo/tasks. Here two lines make that folder inside this clone, and sed takes away the path above it. The film was recorded with an older Git, which puts more blanks behind the path; sed leaves one, like a newer Git. (`/demo/tasks`)

```console
$ git checkout -q -B main
$ git clone -q . demo/tasks
$ cd demo/tasks; git worktree list | sed "s:$OLDPWD::;s/  */ /"
/demo/tasks 97fee04 [main]
```

> The note comes first. Its last line matters: merge back only what you reviewed. (`Merge back only what you reviewed.`)

```console
$ grep -o 'Merge back.*' docs/SANDBOX.md
Merge back only what you reviewed.
```

> Then the Makefile shows two targets. (`claude-worktree`, `claude-worktree-clean`)

```console
$ grep '^claude' Makefile
claude-worktree:
claude-worktree-clean:
```

> Git makes a new branch. The list shows two entries, your checkout and the copy. (`/demo/tasks`, `/demo/tasks-claude-try-it`)

```console
$ cd demo/tasks; git worktree add --quiet ../tasks-claude-try-it -b claude/try-it
$ cd demo/tasks; git worktree list | sed "s:$OLDPWD::;s/  */ /"
/demo/tasks 97fee04 [main]
/demo/tasks-claude-try-it 97fee04 [claude/try-it]
```

> Then one line removes the copy and its branch. Nothing is left to clean up. (`/demo/tasks`)

```console
$ cd demo/tasks; git worktree remove -f ../tasks-claude-try-it; git branch -qD claude/try-it
$ cd demo/tasks; git worktree list | sed "s:$OLDPWD::;s/  */ /"
/demo/tasks 97fee04 [main]
```
