# Lesson 10, the film: Subagent (Narrow-Scope Reviewer)

Runs at tag `L10`. To type it yourself: `git checkout L10` in a fresh clone, then the lines after each `$`.

> Here is the reviewer in the terminal. (`reviewer.md`)

```console
$ ls .claude/agents
reviewer.md
```

> Name, description, and tools sit at the top. Then comes the job. The last line says not to edit files. (`name`, `description`, `tools`, `Do not edit files`)

```console
$ sed -n '2p;3s/ f.*s\./.../p;4p;7p;16s/.*\../.../p' .claude/agents/*
name: reviewer
description: Narrow-scope reviewer... It reports; it does not edit.
tools: Read, Grep, Glob, Bash
You review one change to the task tracker. Nothing else.
...Do not edit files.
```
