# Sandbox and worktree

Permissions (L03) say what Claude may *ask to do*. A sandbox limits what a mistake can *reach*.
Two layers are worth having:

1. **A git worktree per session.** Claude works on its own branch in its own directory.
   Your checkout and your uncommitted work stay out of reach. Throwing the session away
   is one command.
2. **The Claude Code sandbox** (see the `/sandbox` command in Claude Code), which confines
   shell commands to the project directory and an allow-list of network hosts.

## Use it

```
make claude-worktree NAME=try-it        # creates ../tasks-claude-try-it on branch claude/try-it, starts claude
make claude-worktree-clean NAME=try-it  # removes the worktree and the branch
```

## Rule of thumb

A worktree separates files, nothing more: a command that runs there can still change other folders and use the network.
If the session may run commands you have not read, turn on the sandbox, and use the worktree as well. Merge back only
what you reviewed.
