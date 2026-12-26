# Lesson 3, the film: Permissions (Allow, Ask, Deny)

Runs at tag `L03`. To type it yourself: `git checkout L03` in a fresh clone, then the lines after each `$`.

> Git push stands alone under ask. (`git push`)

```console
$ jq .permissions.ask .claude/settings.json
[
  "Bash(git push:*)"
]
```

> Under deny, the fixture appears twice, once for edit, once for write. (`Edit`, `Write`)

```console
$ jq .permissions.deny .claude/settings.json
[
  "Bash(rm -rf:*)",
  "Edit(tests/fixtures/**)",
  "Write(tests/fixtures/**)"
]
```

> Next come the tests. One is named pushing asks first. (`pushing_asks_first`)

```console
$ grep -o 'fn .*_.*()' tests/harness.rs
fn builds_and_tests_are_allowed()
fn pushing_asks_first()
fn rm_rf_and_fixture_edits_are_denied()
fn the_protected_fixture_still_loads()
```

> The test code looks for exact rules in each list. (`git push`)

```console
$ grep -A1 pushing_asks tests/harness.rs
fn pushing_asks_first() {
    assert!(rules("ask").contains(&"Bash(git push:*)".to_string()));
```
