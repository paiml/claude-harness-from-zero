# Lesson 4: Sandbox and Git Worktree

Runs at tag `L04`. To type it yourself: `git checkout L04` in a fresh clone, then the lines after each `$`.

> Here is a worktree in the terminal, from start to finish. The note comes first. Its last line matters: merge back only what you reviewed. (`Merge back only what you reviewed.`)

```console
$ tail -n 4 docs/SANDBOX.md
## Rule of thumb

If the session may run commands you have not read, it runs in a worktree.
If it may reach the network, it runs in the sandbox. Merge back only what you reviewed.
```

> Then the Makefile shows two targets. One adds the worktree, one throws it away. (`git worktree add`, `git worktree remove`)

```console
$ grep -A 2 '^claude-worktree' Makefile
claude-worktree:
	git worktree add -b claude/$(NAME) $(WT)
	cd $(WT) && claude
--
claude-worktree-clean:
	git worktree remove --force $(WT)
	git branch -D claude/$(NAME)
```

> Now the same steps run by hand. Git makes a new branch. (`new branch 'claude/try-it'`)

```console
$ git worktree add -b claude/try-it ../tasks-claude-try-it
Preparing worktree (new branch 'claude/try-it')
HEAD is now at 97fee04 L04: add worktree sandbox note and make target
```

> The list shows two entries, your checkout and the copy. (`harness`, `tasks-claude-try-it`, `entries=2`)

```console
$ git worktree list | sed 's|^[^ ]*/||' | tr -s ' '
harness 97fee04 (detached HEAD)
tasks-claude-try-it 97fee04 [claude/try-it]
$ echo "entries=$(git worktree list | grep -c .)"
entries=2
```

> Then one line removes the copy and its branch. Nothing is left to clean up. (`Deleted branch claude/try-it`, `entries=1`)

```console
$ git worktree remove --force ../tasks-claude-try-it && git branch -D claude/try-it
Deleted branch claude/try-it (was 97fee04).
$ echo "entries=$(git worktree list | grep -c .)"
entries=1
```
