# Lesson 9, the film: Skill (add-feature-test-first)

Runs at tag `L09`. To type it yourself: `git checkout L09` in a fresh clone, then the lines after each `$`.

> You list the folder and find that one file. (`SKILL.md`)

```console
$ ls .claude/skills/add-feature-test-first
SKILL.md
```

> Its header also sets an effort level. Look for the words use when. The film types into one Bash window. Here each line is a Bash of its own, so it starts with the variable that the film typed before. (`Use when`, `effort: medium`)

```console
$ bash -c 'F=.claude/skills/add-feature-test-first/SKILL.md; grep ^effort $F'
effort: medium
$ bash -c 'F=.claude/skills/add-feature-test-first/SKILL.md; sed -n '\''3s/Add.*\(Use.*command\).*/...\1.../p'\'' $F'
description: ...Use when asked to add or change a command...
```

> Then come the next six steps and the rule about fixtures. (`1.Read`, `6.Say`, `Do not edit`)

```console
$ bash -c 'F=.claude/skills/add-feature-test-first/SKILL.md; awk '\''/^[0-9]/{print$1$2}'\'' $F|xargs'
1.Read 2.Write 3.Run 4.Write 5.Run 6.Say
$ bash -c 'F=.claude/skills/add-feature-test-first/SKILL.md; grep -o '\''^Do.*/.'\'' $F'
Do not edit `tests/fixtures/`
```
