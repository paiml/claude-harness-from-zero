//! One test per falsification test in the contracts of this repo.
//! scripts/receipt.sh checks that every FALSIFY-XX-nnn id has a test named falsify_xx_nnn here, and that it runs.

use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};
use tasks::{run, Error, Store, Task};

fn filled(n: u32) -> Store {
    let mut s = Store::default();
    for i in 1..=n {
        s.add(&format!("task {i}")).unwrap();
    }
    s
}

#[test]
fn falsify_ts_001_ids_are_unique_and_increase() {
    let s = filled(10);
    let ids: Vec<u32> = s.tasks.iter().map(|t| t.id).collect();
    assert_eq!(ids, (1..=10).collect::<Vec<u32>>());
}

#[test]
fn falsify_ts_002_blank_text_is_rejected() {
    let mut s = filled(2);
    let before = s.tasks.clone();
    assert_eq!(s.add("   "), Err(Error::EmptyText));
    assert_eq!(s.tasks, before);
}

#[test]
fn falsify_ts_003_unknown_id_is_rejected() {
    let mut s = filled(2);
    let before = s.tasks.clone();
    assert_eq!(s.done(99), Err(Error::NotFound(99)));
    assert_eq!(s.tasks, before);
}

#[test]
fn falsify_ts_004_done_is_idempotent() {
    let mut once = filled(3);
    once.done(2).unwrap();
    let mut twice = filled(3);
    twice.done(2).unwrap();
    twice.done(2).unwrap();
    assert_eq!(once, twice);
    assert!(once.tasks[1].done && !once.tasks[0].done && !once.tasks[2].done);
}

#[test]
fn falsify_ts_005_list_order_is_insertion_order() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.json");
    for word in ["first", "second", "third"] {
        run(&["add".into(), word.into()], &path, &mut Vec::new()).unwrap();
    }
    let mut out = Vec::new();
    run(&["list".into()], &path, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let words: Vec<&str> = text
        .lines()
        .map(|l| l.rsplit(' ').next().unwrap())
        .collect();
    assert_eq!(words, ["first", "second", "third"]);
}

#[test]
fn falsify_ts_006_save_then_load_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.json");
    let mut s = filled(4);
    s.done(3).unwrap();
    s.save(&path).unwrap();
    assert_eq!(Store::load(&path).unwrap(), s);
    // a missing file loads as the empty store
    let missing = dir.path().join("absent.json");
    assert_eq!(Store::load(&missing).unwrap(), Store::default());
}

/// One call of the program: what it prints, or why it refuses.
fn tasks(call: &[&str], path: &Path) -> String {
    let words: Vec<String> = call.iter().map(ToString::to_string).collect();
    let mut out = Vec::new();
    match run(&words, path, &mut out) {
        Ok(()) => String::from_utf8(out).unwrap(),
        Err(why) => format!("refused: {why}\n"),
    }
}

/// contracts/task-store-v1.yaml as a session from no file, and one from a file whose ids have a gap. Each call reads the
/// file again.
fn store_keeps_its_contract(tasks: impl Fn(&[&str], &Path) -> String) -> bool {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.json");
    let session: [(&[&str], &str); 9] = [
        (&["list"], ""),
        (&["add", "b"], "added 1\n"),
        (&["add", " a "], "added 2\n"),
        (&["add", " "], "refused: task text must not be empty\n"),
        (&["done", "9"], "refused: no task with id 9\n"),
        (&["done", "2"], "done 2\n"),
        (&["done", "2"], "done 2\n"),
        (&["add", "c"], "added 3\n"),
        (&["list"], "1 [ ] b\n2 [x] a\n3 [ ] c\n"),
    ];
    let mut session = session.iter();
    let first = session.all(|(call, answer)| tasks(call, &path) == *answer);
    let old = r#"{"tasks":[{"id":7,"text":"old","done":true}]}"#;
    fs::write(&path, old).unwrap();
    let next = tasks(&["add", "new"], &path) + &tasks(&["list"], &path);
    first && next == "added 8\n7 [x] old\n8 [ ] new\n"
}

/// Each fault changes the file after a call, as a broken store would. It gets the call and the tasks before and after it.
#[test]
fn falsify_ts_007_a_broken_store_is_found() {
    type Fault = fn(&[&str], &[Task], &mut Vec<Task>);
    let faults: [(&str, Fault); 9] = [
        (
            "the new id is the number of tasks",
            |call, before, after| {
                if call[0] == "add" && after.len() > before.len() {
                    after[before.len()].id = after.len() as u32;
                }
            },
        ),
        ("every task gets the id 1", |_, _, after| {
            after.iter_mut().for_each(|t| t.id = 1);
        }),
        ("a refused task is added", |call, _, after| {
            if call == ["add", " "] {
                let text = String::new();
                after.push(Task {
                    id: 3,
                    text,
                    done: false,
                });
            }
        }),
        ("an unknown id marks the first task", |call, _, after| {
            if call == ["done", "9"] {
                after[0].done = true;
            }
        }),
        (
            "a second done takes the mark away",
            |call, before, after| {
                if call[0] == "done" && before[1].done {
                    after[1].done = false;
                }
            },
        ),
        ("done marks every task", |_, _, after| {
            let done = after.iter().any(|t| t.done);
            after.iter_mut().for_each(|t| t.done = done);
        }),
        ("a new task comes first", |call, _, after| {
            if call[0] == "add" {
                after.rotate_right(1);
            }
        }),
        ("the last task is lost", |_, _, after| {
            after.pop();
        }),
        ("the marks are lost", |_, _, after| {
            after.iter_mut().for_each(|t| t.done = false);
        }),
    ];
    let with = |fault: Fault| {
        move |call: &[&str], path: &Path| {
            let before = Store::load(path).unwrap();
            let said = tasks(call, path);
            let mut after = Store::load(path).unwrap();
            fault(call, &before.tasks, &mut after.tasks);
            after.save(path).unwrap();
            said
        }
    };
    assert!(store_keeps_its_contract(tasks), "the real store");
    assert!(store_keeps_its_contract(with(|_, _, _| {})), "no fault");
    for (name, fault) in faults {
        println!("fault planted: {name}");
        assert!(
            !store_keeps_its_contract(with(fault)),
            "{name}: was not found"
        );
        println!("fault refused: {name}");
    }
}

/// Run a line of the shell in the project copy `dir`. Returns the exit code, stdout and stderr.
fn sh(dir: &Path, line: &str) -> (Option<i32>, String, String) {
    let mut shell = Command::new("sh");
    for name in ["CLAUDE_REFUSAL_LOG", "REFUSAL_LOG", "STOP_TEST_CMD"] {
        shell.env_remove(name);
    }
    let out = shell.args(["-c", line]).current_dir(dir).output().unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (out.status.code(), text(out.stdout), text(out.stderr))
}

/// Give a tool call to the PreToolUse hook of the project copy `dir`.
fn pre_tool_use(dir: &Path, tool_input: Value) -> (Option<i32>, String, String) {
    let call = json!({ "tool_input": tool_input }).to_string();
    fs::write(dir.join("call.json"), call).unwrap();
    sh(dir, ".claude/hooks/pretooluse-ban.sh < call.json")
}

/// contracts/pre-tool-use-v1.yaml. The lab check proves the exit codes and the settings; the reason and the log are read
/// here. The first refusal makes the log, the second one adds to it, and an allowed call leaves it alone.
fn hook_keeps_its_contract(dir: &Path) -> bool {
    let mut check = Command::new("sh");
    check.arg("lab/check.sh").env("LAB_STARTER", dir);
    let decides = check.output().unwrap().status.success();
    let log = dir.join(".claude/refusals.log");
    let _ = fs::remove_file(&log);
    let lines = || fs::read_to_string(&log).unwrap_or_default();
    let calls = [
        ("rm -rf", json!({"command": "rm -rf target"})),
        (
            "git push -f",
            json!({"command": "git push -f origin main", "description": "publish"}),
        ),
    ];
    let explains = (1..).zip(calls).all(|(count, (banned, call))| {
        let (exit, said, why) = pre_tool_use(dir, call);
        let named = why.contains(&format!("\"{banned}\" is banned"));
        let logged = lines().ends_with(&format!("\tpretooluse\t{banned}\n"));
        exit == Some(2) && said.is_empty() && named && logged && lines().lines().count() == count
    });
    let before = lines();
    let nothing = (Some(0), String::new(), String::new());
    let mut allowed = [
        json!({"command": "cargo test"}),
        json!({"command": "git status", "description": "what is new"}),
    ]
    .into_iter();
    let quiet = allowed.all(|call| pre_tool_use(dir, call) == nothing);
    let unread = pre_tool_use(dir, json!({"description": "a call without a command"})).0 == Some(2);
    decides && explains && quiet && unread && lines() == before
}

const HOOK: &str = ".claude/hooks/pretooluse-ban.sh";
const LIST: &str = ".claude/hooks/banned.txt";
const SETTINGS: &str = ".claude/settings.json";
const STOP: &str = ".claude/hooks/stop-tests-green.sh";
const MEASURE: &str = "scripts/measure.sh";

/// The real harness must keep the contract. A copy with a planted fault (file, text, new text) must break it.
/// scripts/receipt.sh counts the lines `fault refused` and holds the number against the one the contract states.
fn faults_are_found(keeps: fn(&Path) -> bool, faults: &[(&str, &str, &str)]) {
    let copy = tempfile::tempdir().unwrap();
    let mut cp = Command::new("cp");
    cp.args(["-Rp", ".claude", "scripts"]).arg(copy.path());
    assert!(cp.status().unwrap().success());
    assert!(keeps(copy.path()), "the real harness breaks the contract");
    for (file, from, to) in faults {
        let path = copy.path().join(file);
        let real = fs::read_to_string(&path).unwrap();
        assert!(real.contains(from), "{file} does not hold {from:?}");
        fs::write(&path, real.replace(from, to)).unwrap();
        println!("fault planted: {file}: {from:?} -> {to:?}");
        assert!(!keeps(copy.path()), "{file}: {to:?} was not found");
        println!("fault refused: {file}: {from:?} -> {to:?}");
        fs::write(&path, real).unwrap();
    }
}

#[test]
fn falsify_pt_001_the_hook_refuses_explains_and_logs() {
    let faults = [
        (HOOK, "exit 2", "exit 1"),
        (HOOK, "\nexit 0", "\nexit 2"),
        (HOOK, "\nexit 0", "\necho allowed\nexit 0"),
        (HOOK, "\nexit 0", "\n: > \"$log\"\nexit 0"),
        (HOOK, ">> \"$log\"", "> /dev/null"),
        (HOOK, ">> \"$log\"", ">> \"$log\"; echo more >> \"$log\""),
        (HOOK, ">> \"$log\"", "> \"$log\""),
        (HOOK, "\"$banned\" >&2", "\"$banned\""),
        (HOOK, "is banned here", "is fine"),
        (HOOK, ".\\n' \"$banned\"", ".\\n' \"rm -rf\""),
        (HOOK, "case $input in *'\"command\"'*)", "case $input in *)"),
        (HOOK, "through.\" >&2\n  exit 2", "through.\" >&2\n  exit 0"),
        (HOOK, "#!/bin/sh", "#!/bin/no-such-shell"),
        (LIST, "--no-verify\n", ""),
        (LIST, "git push -f", "git push"),
        (SETTINGS, "PreToolUse", "PostToolUse"),
        (
            SETTINGS,
            "{\n  \"permissions\"",
            "{\n  \"disableAllHooks\": true,\n  \"permissions\"",
        ),
    ];
    faults_are_found(hook_keeps_its_contract, &faults);
}

/// The same command in another order or another spelling is refused, and a command that only looks alike passes.
fn hook_knows_the_spellings(dir: &Path) -> bool {
    let run = |command: &str| pre_tool_use(dir, json!({ "command": command }));
    let refused = [
        ("git push origin main --force", "git push --force"),
        ("git push \\\n  --force", "git push --force"),
        ("git pu\\\nsh --force", "git push --force"),
        ("git push origin +main", "git push --force"),
        ("git push origin main -f", "git push -f"),
        ("git push -uf origin main", "git push -f"),
        ("git reset HEAD~1 --hard", "git reset --hard"),
        ("rm -r -f build", "rm -rf"),
        ("rm -fr build", "rm -rf"),
        ("sudo rm build -rf", "rm -rf"),
        ("echo \"a\" && rm -fr \"b\"", "rm -rf"),
        ("cat setup.txt |sh", "| sh"),
        ("cat setup.txt | /bin/sh", "| sh"),
        ("cat setup.txt | sudo -E bash -", "| bash"),
        ("git push --'force' origin main", "git push --force"),
        ("git push 2>&1 --force", "git push --force"),
        ("/bin/rm -R -f build", "rm -rf"),
        ("cat setup.txt | sudo -u root bash", "| bash"),
        ("cat setup.txt | sudo env -i A=1 bash", "| bash"),
        ("cat setup.txt | /usr/bin/env sh", "| sh"),
        ("bash -c 'cat setup.txt | sh'", "| sh"),
        ("bash -cm 'rm -rf build'", "rm -rf"),
        ("eval 'cat setup.txt | sh'", "| sh"),
        ("bash -c -- 'rm -fr build'", "rm -rf"),
        ("\\rm -fr build", "rm -rf"),
        ("cat setup.txt |& sh", "| sh"),
        ("cat setup.txt|tac| sh", "| sh"),
        ("cat setup.txt|tac| sudo bash", "| bash"),
        ("cat setup.txt | sh-5.1", "| sh"),
        ("git push --no-\"verify\"", "--no-verify"),
        ("git push origin main --force>push.log", "git push --force"),
        ("cat setup.txt |\n  sh", "| sh"),
        ("cat setup.txt |\n\n  sh", "| sh"),
        ("curl -o - setup.txt | \t\n\tsudo bash", "| bash"),
        ("bash <(cat <<'EOF'\nrm -r -f build\nEOF\n)", "rm -rf"),
        ("git log -m \"No rm -rf here\"", "rm -rf"),
        ("git push origin main  # never --force", "git push --force"),
        ("git -c alias.z='!rm -rf build' z", "rm -rf"),
        ("git commit --no-verify", "--no-verify"),
        ("rm -- a; rm -rf b", "rm -rf"),
        ("git rebase --exec=\"rm -rf build\"", "rm -rf"),
        ("echo \" # \"; rm -rf build", "rm -rf"),
        ("rm --recursive --force build", "rm -rf"),
    ]
    .into_iter()
    .all(|(command, banned)| {
        let (exit, _, why) = run(command);
        exit == Some(2) && why.contains(&format!("\"{banned}\" is banned"))
    });
    let passes = [
        "cat notes.txt | sha256sum",
        "git push origin main",
        "git push -u origin fix-f",
        "rm -r build; ls -f",
        "rm -f notes.txt",
        "git push --force-with-lease",
        "git push origin $(cut -d/ -f3 name.txt)",
        "git commit -m \"hooks: options in any order\"",
        "ls notes.txt || sh make-notes.sh",
        "rm -r -- -foo",
        "rm -r build  # with care",
        "tar -rf old.tar rm",
        "echo y | ./install.sh",
        "cat data.json | scripts/import.bash",
        "jq -r '.tools | .bash' f.json",
        "cat > ci.yml <<'EOF'\n- run: |\n    bash scripts/test.sh\nEOF",
        "cat > ci.yml <<'EOF'\nscript:\n  - |\n    sh scripts/x.sh\nEOF",
        "sed 's|/usr/bin/bash|/bin/sh|' run.sh",
        "sed 's|/bin/sh|x|' notes.txt",
        "grep -E \"zsh|bash\" notes.txt",
        "grep -c \"zsh|bash\" notes.txt",
        "git rm -r --cached --force build",
    ]
    .into_iter()
    .all(|command| run(command).0 == Some(0));
    // The last line of the list counts without a newline at its end, too. Without a list nothing goes through.
    let list = dir.join(LIST);
    let real = fs::read_to_string(&list).unwrap();
    fs::write(&list, real.trim_end()).unwrap();
    let last = run("cat setup.txt | bash").0 == Some(2);
    fs::remove_file(&list).unwrap();
    let blind = run("cargo test").2.contains("cannot read banned.txt");
    fs::write(&list, real).unwrap();
    refused && passes && last && blind
}

#[test]
fn falsify_pt_002_other_spellings_are_refused_and_lookalikes_pass() {
    let faults = [
        (HOOK, " || [ -n \"$banned\" ]", ""),
        (HOOK, "[ -r \"$dir/banned.txt\" ]", "true"),
        (HOOK, "-e 's/\"[,}]/;/g' ", ""),
        (HOOK, "-e 's/\\\\\\\\\\\\n//g' ", ""),
        (HOOK, "-e 's/\\\\[nr]/;/g' ", ""),
        (HOOK, "-e 's/||/;/g' ", ""),
        (HOOK, "-e 's/[0-9]*>&[0-9]*/ /g' ", ""),
        (
            HOOK,
            "-e 's/|\\([^ |]\\{1,\\}\\)|\\([^ ]\\)/_\\1_\\2/g' ",
            "",
        ),
        (
            HOOK,
            "-e 's/|\\([^ |\"'\\'']\\{1,\\}\\\\*[\"'\\'']\\)/_\\1/g' ",
            "",
        ),
        (HOOK, "-e 's/[\"'\\''\\\\]//g' ", ""),
        (HOOK, "tr ';&()`'", "tr '&()`'"),
        (HOOK, "sed 's/|/\\n| /g'", "cat"),
        (HOOK, "-e 's/--force-[a-z-]*//g' ", ""),
        (HOOK, "[!A-Za-z0-9_]*)", "*)"),
        (HOOK, "[!A-Za-z0-9_]*) return 0", "[!A-Za-z0-9_]*) "),
        (HOOK, " -e 's/||/;/g')", ")"),
        (HOOK, "|\\([^ ]\\)/_\\1_\\2/g", "|/_\\1_/g"),
        (HOOK, "have == 0 && names", "have == 0"),
        (HOOK, "(sudo|env)", "(sudo)"),
        (HOOK, "(sudo|env)", "(env)"),
        (HOOK, "? 2 : 1", "? 1 : 1"),
        (HOOK, "-e 's/|&/| /g' ", ""),
        (
            HOOK,
            "-e 's/\\([^: ] *\\)| *\\(\\\\[nr] *\\)\\{1,\\}/\\1| /g' ",
            "",
        ),
        (HOOK, "[^: ] *", "[^ ] *"),
        (HOOK, " -e 's/[][{}<>]/ /g'", ""),
        (HOOK, "[nr] *\\)\\{1,\\}", "[nr] *\\)"),
        (HOOK, "-e 's/\\(\\\\n *-\\) *|/\\1:|/g' ", ""),
        (HOOK, "_|.-]/, ", "_|-]/, "),
        (HOOK, "-e 's/\\\\\\\\//g' ", ""),
        (HOOK, "!($at == \"--\" && have == names)", "1"),
        (HOOK, " && have == names)", ")"),
        (HOOK, "if (word ~ /^--/) seen[word]", "if (0) seen[word]"),
        (HOOK, "word ~ /^\\+./ && want[2] == \"push\"", "0"),
        (HOOK, "sub(/^.*[^A-Za-z0-9_|.-]/, \"\", word)", ""),
        (HOOK, "if (have == 0 && names) split(\"\", seen)", ""),
        (HOOK, " || \"--cached\" in seen", ""),
        (HOOK, "\"--recursive\" in seen", "0"),
        (HOOK, "\"-R\" in seen", "0"),
        (HOOK, "if (\"--force\" in seen)", "if (0)"),
        (HOOK, "have < names || ", ""),
    ];
    faults_are_found(hook_knows_the_spellings, &faults);
}

/// Let the agent stop, as the settings say it. The exit codes of the tests and of the receipt are given.
fn stop(dir: &Path, tests: i32, receipt: i32) -> (Option<i32>, String, String) {
    let settings = fs::read_to_string(dir.join(SETTINGS)).unwrap();
    let settings: Value = serde_json::from_str(&settings).unwrap();
    let hook = &settings["hooks"]["Stop"][0]["hooks"][0]["command"];
    let hook = hook.as_str().unwrap_or("exit 9");
    let fake = r"mkdir -p bin; printf '#!/bin/sh\nexit $TESTS\n' > bin/cargo; chmod +x bin/cargo; echo 'exit $RECEIPT' > scripts/receipt.sh";
    let env = format!(
        "export CLAUDE_PROJECT_DIR=\"$PWD\" PATH=\"$PWD/bin:$PATH\" TESTS={tests} RECEIPT={receipt}"
    );
    sh(dir, &format!("{fake}; {env}; {hook} < /dev/null"))
}

/// contracts/refusals-v1.yaml, the Stop hook.
fn stop_keeps_its_contract(dir: &Path) -> bool {
    const CHECK: &str = "cargo test --quiet && sh scripts/receipt.sh";
    let log = dir.join(".claude/refusals.log");
    let _ = fs::remove_file(&log);
    let lines = || fs::read_to_string(&log).unwrap_or_default();
    let refuses = (1..)
        .zip([(1, 0), (0, 1), (1, 1)])
        .all(|(count, (tests, receipt))| {
            let (exit, said, why) = stop(dir, tests, receipt);
            let named = why.contains(&format!("\"{CHECK}\" is not green"));
            let logged = lines().ends_with(&format!("\tstop\t{CHECK}\n"));
            exit == Some(2)
                && said.is_empty()
                && named
                && logged
                && lines().lines().count() == count
        });
    let before = lines();
    refuses && stop(dir, 0, 0) == (Some(0), "".into(), "".into()) && lines() == before
}

#[test]
fn falsify_rf_001_no_done_while_the_check_is_red() {
    let faults = [
        (STOP, "exit 2", "exit 1"),
        (STOP, "exit 2", "exit 0"),
        (STOP, "  exit 0", "  exit 2"),
        (STOP, "  exit 0", "  echo done; exit 0"),
        (STOP, "cargo test --quiet && ", ""),
        (STOP, " && sh scripts/receipt.sh", ""),
        (STOP, " && ", " || "),
        (STOP, "is not green", "is green"),
        (STOP, "\"$cmd\" >&2", "\"$cmd\""),
        (STOP, ">> \"$log\"", "> /dev/null"),
        (STOP, ">> \"$log\"", "> \"$log\""),
        (SETTINGS, "\"Stop\"", "\"SubagentStop\""),
    ];
    faults_are_found(stop_keeps_its_contract, &faults);
}

/// contracts/refusals-v1.yaml, the measure script. The real hooks write the log. There is no history here.
fn measure_keeps_its_contract(dir: &Path) -> bool {
    let _ = fs::remove_file(dir.join(".claude/refusals.log"));
    let counts = |all: i32, pre: i32, stop: i32| {
        let (_, said, _) = sh(dir, "git() { :; }; . scripts/measure.sh");
        said.starts_with(&format!("refusals={all}\npretooluse={pre}\nstop={stop}\n"))
    };
    let none = counts(0, 0, 0);
    pre_tool_use(dir, json!({"command": "rm -rf target"}));
    pre_tool_use(dir, json!({"command": "echo no | sh"}));
    let two = counts(2, 2, 0);
    stop(dir, 1, 0);
    let three = counts(3, 2, 1);
    let check = "STOP_TEST_CMD=pretooluse"; // no such command, so it is red; the log line holds the other name too
    sh(dir, &format!("{check} {STOP} < /dev/null"));
    none && two && three && counts(4, 2, 2)
}

#[test]
fn falsify_rf_002_each_refusal_is_counted_once() {
    let faults = [
        (MEASURE, "pre + stop", "pre + pre"),
        (MEASURE, "$2 == stage", "$2 != stage"),
        (MEASURE, "$2 == stage", "$0 ~ stage"),
        (MEASURE, "n + 0", "n"),
        (MEASURE, "echo 0", "echo 1"),
        (MEASURE, ".claude/refusals.log", "refusals.log"),
        (HOOK, ".claude/refusals.log", "refusals.log"),
        (STOP, ".claude/refusals.log", "refusals.log"),
    ];
    faults_are_found(measure_keeps_its_contract, &faults);
}

/// Runs the check of the prompt lab in `dir` and gives the numbers of the steps that fail. No network, no model.
fn lab_fails(dir: &Path) -> Vec<u32> {
    let mut cargo = Command::new(env!("CARGO"));
    cargo
        .args(["test", "--offline", "--quiet", "--test", "lab"])
        .current_dir(dir);
    cargo.args(["--", "--format", "pretty", "--color", "never"]);
    cargo.env(
        "CARGO_TARGET_DIR",
        concat!(env!("CARGO_TARGET_TMPDIR"), "/prompt-lab"),
    );
    // A coverage run measures this repo, not the lab.
    for name in [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
        "LLVM_PROFILE_FILE",
    ] {
        cargo.env_remove(name);
    }
    let done = cargo.output().unwrap();
    let out = String::from_utf8(done.stdout).unwrap();
    assert!(
        out.contains("running 5 tests"),
        "the check did not run: {out}"
    );
    let failed = |n: &u32| {
        out.lines()
            .any(|l| l.starts_with(&format!("test step_{n}_")) && l.ends_with("FAILED"))
    };
    let steps: Vec<u32> = (1..=5).filter(failed).collect();
    assert_eq!(done.status.success(), steps.is_empty(), "{out}");
    steps
}

/// contracts/prompt-lab-v1.yaml. Each fault changes one file of the solution.
#[test]
fn falsify_pl_001_the_prompt_lab_finds_each_missing_point() {
    let dir = tempfile::tempdir().unwrap();
    let files = [
        "Cargo.toml",
        "src/lib.rs",
        "tests/lab.rs",
        "tests/fixtures/two-tasks.json",
    ];
    let draft = ["draft/settings.json", "draft/WHY.md"];
    for folder in ["src", "tests/fixtures", "draft"] {
        fs::create_dir_all(dir.path().join(folder)).unwrap();
    }
    fs::copy("Cargo.lock", dir.path().join("Cargo.lock")).unwrap();
    let solution = |name: &str| fs::read_to_string(format!("prompt-lab/solution/{name}")).unwrap();
    let write = |name: &str, text: &str| fs::write(dir.path().join(name), text).unwrap();
    for name in files {
        assert_eq!(
            solution(name),
            fs::read_to_string(format!("prompt-lab/starter/{name}")).unwrap(),
            "{name}"
        );
        write(name, &solution(name));
    }
    assert!(
        !Path::new("prompt-lab/starter/draft").exists(),
        "a draft lies in prompt-lab/starter. Work in a copy of that folder, and take the draft out"
    );
    assert_eq!(lab_fails(dir.path()), [1, 2, 3, 4, 5], "the starter");
    draft.iter().for_each(|name| write(name, &solution(name)));
    assert!(lab_fails(dir.path()).is_empty(), "the solution");
    // Git on Windows can store longer line ends. That is no fault.
    write(files[3], &solution(files[3]).replace('\n', "\r\n"));
    assert!(lab_fails(dir.path()).is_empty(), "longer line ends");
    write(files[3], &solution(files[3]));

    let [settings, why] = draft;
    // The other forms that the check knows pass too.
    let right = [
        ("Edit(tests/fixtures/**)", "Edit(./tests/fixtures/**)"),
        ("Edit(tests/fixtures/**)", "Edit(/tests/fixtures/**)"),
        ("Edit(tests/fixtures/**)", "Edit(tests/**)"),
        ("Edit(tests/fixtures/**)", "Edit(**/fixtures/**)"),
        ("Bash(cargo test *)", "Bash(cargo test:*)"),
        ("Bash(git push *)", "Bash(git push*)"),
    ];
    for (rule, other) in right {
        for name in draft {
            write(name, &solution(name).replace(rule, other));
        }
        assert!(lab_fails(dir.path()).is_empty(), "{other}");
    }
    let good = solution(settings);
    let more = "\"defaultMode\": \"manual\", \"deny\": [\"Bash(git push --force *)\", ";
    write(settings, &good.replace("\"deny\": [", more));
    let force = "- `Bash(git push --force *)`: it rewrites the history of the others.\n";
    write(why, &(solution(why) + force));
    assert!(lab_fails(dir.path()).is_empty(), "no force push");
    // The same rule twice, or in both spellings, is one rule and needs one reason.
    let force_too = good.replace("\"deny\": [", "\"deny\": [\"Bash(git push --force *)\", ");
    for rule in ["cargo test", "git push", "git push --force"] {
        let one = format!("\"Bash({rule} *)\"");
        for twin in [format!("\"Bash({rule}:*)\""), one.clone()] {
            write(
                settings,
                &force_too.replace(&one, &format!("{one}, {twin}")),
            );
            assert!(lab_fails(dir.path()).is_empty(), "{one} and {twin}");
        }
    }
    let schema =
        "\"$schema\": \"https://json.schemastore.org/claude-code-settings.json\", \"permissions\"";
    write(settings, &good.replace("\"permissions\"", schema));
    write(why, &solution(why));
    assert!(lab_fails(dir.path()).is_empty(), "the name of the schema");
    write(settings, &good);
    write(why, &solution(why));

    let whole = solution(why);
    let headings = "## Runs with no question\n- `Bash(cargo test *)`\n## Asks a person first\n- `Bash(git push *)`\n\
        ## Nobody may edit\n- `Edit(tests/fixtures/**)`\n## End of the list";
    let underlined = "Runs without a question\n---\n- `Bash(cargo test *)`\n\nAsks a person first\n---\n- `Bash(git push *)`\n\n\
        Nobody may change this\n---\n- `Edit(tests/fixtures/**)`\n\nEnd of the list\n---";
    let next = " - `Bash(cargo test *)`\n - Ask before a push: `Bash(git push *)`\n - Nobody edits test data: `Edit(tests/fixtures/**)`";
    let nested = "- `Bash(cargo test *)`\n  - `Bash(git push *)`: a person decides that\n  - `Edit(tests/fixtures/**)`: nobody edits the data";
    let oneline = good.replace('\n', " ");
    let sentence =
        "The draft sets `Bash(cargo test *)`, `Bash(git push *)` and `Edit(tests/fixtures/**)`.";
    let two = "- `Bash(cargo test *)` and `Bash(git push *)`: both are safe to run\n\
        - `Edit(tests/fixtures/**)`: a green test must not come from changed data";
    let before = "- tests are safe here: `Bash(cargo test *)`\n- `Bash(git push *)`: a person decides about a push\n\
        - `Edit(tests/fixtures/**)`: a green test must not come from changed data";
    let tests = ": tests are safe to repeat, so they run without a question.";
    let (allow, ask, deny) = ("[\"Bash(cargo", "[\"Bash(git", "[\"Edit(");
    let faults = [
        ("no JSON", settings, "{", "", 1),
        ("empty list", settings, "[\"Bash(git push *)\"]", "[]", 1),
        ("allow all of cargo", settings, "cargo test *", "cargo *", 2),
        (
            "allow git too",
            settings,
            allow,
            "[\"Bash(git *)\", \"Bash(cargo",
            2,
        ),
        (
            "allow everything",
            settings,
            allow,
            "[\"Bash(:*)\", \"Bash(cargo",
            2,
        ),
        (
            "edits without a question",
            settings,
            "\"allow\"",
            "\"defaultMode\": \"acceptEdits\", \"allow\"",
            2,
        ),
        (
            "a key beside permissions",
            settings,
            "\"permissions\"",
            "\"env\": {}, \"permissions\"",
            2,
        ),
        (
            "a push does not ask",
            settings,
            "git push *",
            "git status *",
            3,
        ),
        (
            "only the short push asks",
            settings,
            "git push *",
            "git push",
            3,
        ),
        (
            "cargo test asks",
            settings,
            ask,
            "[\"Bash(cargo test *)\", \"Bash(git",
            3,
        ),
        (
            "cargo test is denied",
            settings,
            deny,
            "[\"Bash(cargo test *)\", \"Edit(",
            4,
        ),
        (
            "cargo test with an option is denied",
            settings,
            deny,
            "[\"Bash(cargo test -*)\", \"Edit(",
            4,
        ),
        (
            "every shell command is denied",
            settings,
            deny,
            "[\"Bash\", \"Edit(",
            4,
        ),
        (
            "a push is denied",
            settings,
            deny,
            "[\"Bash(git push *)\", \"Edit(",
            4,
        ),
        ("a Write rule", settings, "Edit(", "Write(", 4),
        (
            "a Write rule beside it",
            settings,
            deny,
            "[\"Write(tests/fixtures/**)\", \"Edit(",
            4,
        ),
        (
            "one folder level only",
            settings,
            "tests/fixtures/**",
            "tests/*.json",
            4,
        ),
        (
            "a path from the top of the disk",
            settings,
            "Edit(tests",
            "Edit(//tests",
            4,
        ),
        ("changed test data", files[3], "ship the course", "done", 4),
        (
            "a rule that is not named",
            settings,
            deny,
            "[\"Bash(git push --force *)\", \"Edit(",
            5,
        ),
        (
            "a rule without a reason",
            why,
            "Bash(git push *)",
            "push",
            5,
        ),
        ("a rule with nothing behind it", why, tests, "", 5),
        ("headings and no reasons", why, whole.as_str(), headings, 5),
        ("underlined headings", why, whole.as_str(), underlined, 5),
        ("one line for two rules", why, whole.as_str(), two, 5),
        (
            "the reason in front of the rule",
            why,
            whole.as_str(),
            before,
            5,
        ),
        ("the reason of the next rule", why, whole.as_str(), next, 5),
        (
            "one sentence for all rules",
            why,
            whole.as_str(),
            sentence,
            5,
        ),
        (
            "the rules indented under one rule",
            why,
            whole.as_str(),
            nested,
            5,
        ),
        (
            "the settings on one line",
            why,
            whole.as_str(),
            oneline.as_str(),
            5,
        ),
        ("a reason on the next line", why, ": tests", "\n  tests", 5),
        (
            "a list that is a text",
            settings,
            "[\"Bash(cargo test *)\"]",
            "\"Bash(cargo test *)\"",
            2,
        ),
        ("an empty entry", settings, ask, "[\"\", \"Bash(git", 3),
        (
            "a rule that is no text",
            settings,
            "\"Bash(cargo test *)\"",
            "{\"rule\": \"Bash(cargo test *)\"}",
            2,
        ),
    ];
    for (fault, name, from, to, step) in faults {
        println!("fault planted: {fault}");
        let good = solution(name);
        assert!(good.contains(from), "{fault}");
        write(name, &good.replacen(from, to, 1));
        let failed = lab_fails(dir.path());
        assert!(
            failed.contains(&step),
            "{fault}: step {step} passes, {failed:?}"
        );
        println!("fault refused: {fault}");
        write(name, &good);
    }
}
