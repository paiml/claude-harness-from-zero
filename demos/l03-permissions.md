# Lesson 3: Permissions (Allow, Ask, Deny)

Runs at tag `L03`. To type it yourself: `git checkout L03` in a fresh clone, then the lines after each `$`.

> Here is the settings file in the terminal. Git push stands alone under ask. Under deny, the fixtures appear twice: once for edit, once for write. (`Bash(git push:*)`, `Edit(tests/fixtures/**)`, `Write(tests/fixtures/**)`)

```console
$ cat .claude/settings.json
{
  "permissions": {
    "allow": [
      "Bash(cargo build:*)",
      "Bash(cargo test:*)",
      "Bash(cargo fmt:*)",
      "Bash(cargo clippy:*)",
      "Bash(make check)"
    ],
    "ask": [
      "Bash(git push:*)"
    ],
    "deny": [
      "Bash(rm -rf:*)",
      "Edit(tests/fixtures/**)",
      "Write(tests/fixtures/**)"
    ]
  }
}
```

> Next come the tests. One is named pushing asks first. (`pushing_asks_first`)

```console
$ grep -n 'fn ' tests/harness.rs
6:fn settings() -> Value {
11:fn rules(kind: &str) -> Vec<String> {
21:fn builds_and_tests_are_allowed() {
28:fn pushing_asks_first() {
33:fn rm_rf_and_fixture_edits_are_denied() {
41:fn the_protected_fixture_still_loads() {
```

> The test code looks for exact rules in each list. Rules can have tests, the same as code. (`rules("allow")`, `rules("ask")`, `rules("deny")`)

```console
$ sed -n '20,38p' tests/harness.rs
#[test]
fn builds_and_tests_are_allowed() {
    let allow = rules("allow");
    assert!(allow.contains(&"Bash(cargo build:*)".to_string()));
    assert!(allow.contains(&"Bash(cargo test:*)".to_string()));
}

#[test]
fn pushing_asks_first() {
    assert!(rules("ask").contains(&"Bash(git push:*)".to_string()));
}

#[test]
fn rm_rf_and_fixture_edits_are_denied() {
    let deny = rules("deny");
    assert!(deny.contains(&"Bash(rm -rf:*)".to_string()));
    assert!(deny.contains(&"Edit(tests/fixtures/**)".to_string()));
    assert!(deny.contains(&"Write(tests/fixtures/**)".to_string()));
}
```
