Write a draft of Claude Code permission rules for this project. Create exactly two files and change nothing else.

1. draft/settings.json: valid JSON with permissions.allow, permissions.ask and permissions.deny.
   - allow: only Bash(cargo test *). Do not allow all of cargo, git or Bash.
   - ask: Bash(git push *)
   - deny: Edit(tests/fixtures/**). Do not add a Write(...) rule, because Claude Code does not match Write rules with a path.
2. draft/WHY.md: one line for each rule. Copy the rule exactly as it stands in the JSON, then say in one short sentence why it is there.

Before you finish, read both files again and check that every rule in the JSON is in WHY.md.
