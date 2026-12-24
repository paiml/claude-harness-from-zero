//! Every demo in `demos/` runs for real and must print what its file says.
//!
//! A demo is an intro, then again and again one quote (what the lesson claims) and one `console` block (the commands
//! and their recorded output). Each `code` word of the quote must stand in that output. Nothing else may be in the file.
//! It runs in a fresh clone at the tag it names. After a wanted change: `UPDATE_DEMOS=1 cargo test --test demos every_demo`.

use std::process::{Command, Stdio};

const OPEN: &str = "\n\n```console\n";

/// Run the commands in one shell, in a fresh clone at `tag`. Returns the output of each command.
fn run(commands: &[&str], tag: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let clone = dir.path().join("harness");
    let ok = Command::new("git")
        .args(["-c", "advice.detachedHead=false", "clone", "-q", "-b", tag])
        .arg(env!("CARGO_MANIFEST_DIR"))
        .arg(&clone)
        .status()
        .unwrap();
    assert!(ok.success(), "no tag {tag} in this clone: run `make tags`");
    let mut script = String::from("exec 2>&1\n");
    for c in commands {
        script += &format!("{c}\nprintf '\\036'\n");
    }
    std::fs::write(dir.path().join("demo.sh"), script).unwrap();
    let out = Command::new("sh")
        .arg("../demo.sh")
        .current_dir(&clone)
        .env_clear()
        .envs([("PATH", "/usr/bin:/bin"), ("LC_ALL", "C"), ("TZ", "UTC")])
        .env("HOME", dir.path())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let parts: Vec<String> = text.split('\u{1e}').map(hide_times).collect();
    assert_eq!(parts.len(), commands.len() + 1, "the shell stopped early");
    parts
}

/// `2026-01-31T12:00:00Z` becomes `<time>`. Times are the only part of a run that may differ.
fn hide_times(text: &str) -> String {
    let fits = |(c, p): (u8, &u8)| (*p == b'd' && c.is_ascii_digit()) || c == *p;
    let is_time = |w: &str| w.bytes().zip(b"dddd-dd-ddTdd:dd:ddZ").all(fits);
    text.split_inclusive(['\t', ' ', '\n'])
        .map(|w| match w.get(..20) {
            Some(t) if is_time(t) => format!("<time>{}", &w[20..]),
            _ => w.to_string(),
        })
        .collect()
}

/// Does an output line hold `claim` as whole words? `commits=1` is not in `commits=12`.
fn shows(block: &str, claim: &str) -> bool {
    let free = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    let whole = |l: &str| {
        l.match_indices(claim)
            .any(|(i, _)| free(l[..i].chars().last()) && free(l[i + claim.len()..].chars().next()))
    };
    !claim.is_empty() && block.lines().any(|l| !l.starts_with("$ ") && whole(l))
}

/// Run a demo and write it again with the real output. Err when the file breaks a rule.
fn replay(demo: &str) -> Result<String, String> {
    let (intro, body) = demo.split_once("\n> ").ok_or("no quote")?;
    let hidden = |l: &str| l.starts_with("$ ") || l.starts_with("```");
    if intro.lines().any(hidden) {
        return Err("a command stands before the first quote".into());
    }
    let (_, tag) = intro.split_once("Runs at tag `").ok_or("no tag is named")?;
    let body = body
        .strip_suffix("\n```\n")
        .ok_or("text after the last block")?;
    let commands: Vec<&str> = body.lines().filter_map(|l| l.strip_prefix("$ ")).collect();
    let mut outputs = run(&commands, tag.split('`').next().unwrap_or(tag)).into_iter();
    let mut fresh = intro.to_string();
    for step in body.split("\n```\n\n> ") {
        let (quote, old) = step.split_once(OPEN).ok_or("a quote has no block")?;
        let block: String = old
            .lines()
            .filter(|l| l.starts_with("$ "))
            .map(|c| format!("{c}\n{}", outputs.next().unwrap_or_default()))
            .collect();
        let claims: Vec<&str> = quote.split('`').skip(1).step_by(2).collect();
        if claims.is_empty() || quote.contains('\n') {
            return Err(format!("not one line with a claim: {quote}"));
        }
        if let Some(c) = claims.into_iter().find(|c| !shows(&block, c)) {
            return Err(format!("the lesson says `{c}`, the demo does not show it"));
        }
        fresh += &format!("\n> {quote}{OPEN}{block}```\n");
    }
    Ok(fresh)
}

/// The recorded demo is, letter by letter, what a run prints today.
fn check(demo: &str) -> Result<(), String> {
    let fresh = replay(demo)?;
    let differs = |(new, old): &(&str, &str)| new != old;
    match fresh.lines().zip(demo.lines()).find(differs) {
        _ if fresh == demo => Ok(()),
        Some((new, old)) => Err(format!("recorded: {old}\nprinted:  {new}")),
        None => Err("recorded and printed differ in length".into()),
    }
}

#[test]
fn every_demo_prints_what_its_file_says() {
    let update = std::env::var("UPDATE_DEMOS").is_ok_and(|v| v == "1");
    let files = std::fs::read_dir("demos").unwrap().map(|f| f.unwrap());
    let shown = files.filter(|f| !f.file_name().to_string_lossy().starts_with('.'));
    let paths: Vec<_> = shown.map(|f| f.path()).collect();
    assert!(!paths.is_empty(), "no demo was run");
    for path in paths {
        let demo = std::fs::read_to_string(&path).unwrap();
        if update {
            std::fs::write(&path, replay(&demo).unwrap()).unwrap();
        } else if let Err(why) = check(&demo) {
            panic!("{}: {why}", path.display());
        }
    }
}

#[test]
fn a_changed_demo_is_refused() {
    let good = include_str!("../demos/l11-measure.md");
    assert_eq!(check(good), Ok(()));
    let says = "> You run the measure script first.";
    for (from, to, why) in [
        ("\nrefusals=0\n", "\nrefusals=3\n", "recorded: refusals=3"),
        ("\nexit=2\n", "\n", "recorded: ```"),
        ("(`refusals=1`", "(`refusals=2`", "says `refusals=2`"),
        ("(`refusals=0`)", "(`commits=1`)", "says `commits=1`"), // it prints commits=12
        ("(`refusals=0`)", "(``refusals=9``)", "says ``"),
        ("(`refusals=0`)", "", "not one line with a claim"),
        ("git push --force\"}}'", "ls\"}}'", "does not show it"),
        (says, "> Nine. (`refusals=9`)\n> You", "not one line"),
        (says, "```sh\n$ ls\n```\n\n> You", "before the first"),
        ("```console", "```sh", "a quote has no block"),
        ("> The log", "> 9 (`9`)\n\n> The log", "not one line"),
        ("\n", "\r\n", "text after the last block"),
    ] {
        let bad = good.replacen(from, to, if from == "\n" { usize::MAX } else { 1 });
        assert_ne!(bad, good, "the fault {to:?} was not planted");
        let said = check(&bad).expect_err(to);
        assert!(said.contains(why), "{to:?} was refused, but for: {said}");
    }
}
