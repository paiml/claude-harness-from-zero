# Prompt Lab: Ask Claude Code for Safe Permission Rules

**Time:** about 20 minutes. **You need:** Claude Code, Rust and git on your own computer.

You write one prompt. Claude Code writes two files from it. A check tells you what is missing. Then you make the prompt better and run it again.

## The task

The folder `starter/` holds a tiny Rust project with test data in `tests/fixtures/`. You write no Rust. Get Claude Code to write:

| File | What must be in it |
|---|---|
| `draft/settings.json` | Three lists. Tests run without a question, and nothing else does. A push asks first. Nobody edits the fixtures. |
| `draft/WHY.md` | One line for each rule: the rule, and why it is there. |

Claude writes a draft, not your real settings. You read it first. That is the habit this lab trains.

## Step 1: see it fail

Copy the starter to a folder of its own. There Claude Code cannot see the solution by chance.

```sh
git clone https://github.com/paiml/claude-harness-from-zero
cp -r claude-harness-from-zero/prompt-lab/starter my-prompt-lab
cd my-prompt-lab
cargo test
```

All five tests fail. There is no draft yet.

## Step 2: write your first prompt

Open `prompt.md` and write your prompt there. Then start Claude Code in this folder, paste the prompt, and let it work:

```sh
claude
```

Claude may write only in `draft/`. If it wants to change a file in `tests/`, say no: the check must stay as it is.

## Step 3: check the result

```sh
cargo test
```

Read the first line that says what is missing.

The check looks at the two files, not at your prompt. To keep it small, it knows only these forms:

| Where | Forms that the check knows |
|---|---|
| `allow` | `Bash(cargo test *)` or `Bash(cargo test)`, and nothing else |
| `ask` | `Bash(git push *)` or `Bash(git push*)`, and nothing else |
| `deny` | one or more of `Edit(tests/fixtures/**)`, `Edit(./tests/fixtures/**)`, `Edit(/tests/fixtures/**)`, `Edit(tests/**)`, `Edit(**/fixtures/**)`. `Bash(git push --force *)` may stand beside them. |
| `defaultMode` | absent, `"default"` or `"manual"` (both names mean the same mode) |
| other keys | none, except `$schema` |
| `WHY.md` | one line for each rule. The line names exactly this one rule, and three words or more stand behind the rule. A line that names two rules or none does not count. |

`:*` at the end of a rule is read like ` *`. Every other rule or key is refused with the words "This check knows only". That does not mean that the rule is wrong. It means that this small check cannot judge it.

It is a check for practice, not a proof that the rules are safe. It cannot say if a reason is good. Read the draft yourself, too.

## Step 4: make the prompt better

Change the prompt, not the draft. Remove the draft with `rm -r draft`, start a new session, paste the new prompt, and run the check again. Go on until all five tests pass. Do not write "make the tests pass" into the prompt: Claude can read the check, and then you learn nothing about your prompt.

A strong prompt says five things:

1. which file to write, and where
2. what must be allowed, and that nothing wider is allowed
3. what must ask first
4. what must never change, and which kind of rule protects it: `Edit(path)`, because Claude Code [does not match](https://code.claude.com/docs/en/permissions) a `Write(path)` rule
5. what else you want to see, here the reasons

## Step 5: compare

Open `../claude-harness-from-zero/prompt-lab/solution/prompt.md`. Which of the five things did your first prompt leave out?

## No Claude Code?

Read `prompt.md` and `draft/` in the folder `solution/`. Copy the folder `draft` into `my-prompt-lab`, take one rule out, and run `cargo test`. The check says what is missing now.
