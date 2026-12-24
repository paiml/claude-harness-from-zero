//! Every demo in `demos/` runs for real and must print what its file says.
//!
//! A demo is a Markdown file. A quote says what the lesson claims; the `console` block under it holds the
//! commands and their recorded output. Each `code` word in a quote must stand in the output of its block.
//! The demo runs in a fresh clone at the tag it names. After a wanted change: `UPDATE_DEMOS=1 cargo test --test demos`.

use std::path::Path;
use std::process::{Command, Stdio};

const FENCE: &str = "```console\n";

/// Run the commands of a demo in one shell, in a fresh clone at `tag`. Returns the output of each command.
fn run(commands: &[&str], tag: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let clone = dir.path().join("harness");
    let ok = Command::new("git")
        .args(["-c", "advice.detachedHead=false", "clone", "-q", "-b", tag])
        .arg(env!("CARGO_MANIFEST_DIR"))
        .arg(&clone)
        .status()
        .unwrap();
    assert!(ok.success(), "tag {tag} is missing: git fetch --tags");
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

/// `2026-01-31T12:00:00Z` becomes `<time>`: the only part of a run that may differ.
fn hide_times(text: &str) -> String {
    let is_time = |w: &str| {
        w.len() == 20
            && w.bytes()
                .zip(b"dddd-dd-ddTdd:dd:ddZ")
                .all(|(c, p)| (*p == b'd' && c.is_ascii_digit()) || c == *p)
    };
    text.split_inclusive(['\t', ' ', '\n'])
        .map(|w| match w.get(..20) {
            Some(t) if is_time(t) => format!("<time>{}", &w[20..]),
            _ => w.to_string(),
        })
        .collect()
}

/// The `code` words of the last quote in `text`: what the lesson claims about the block that follows.
fn claims(text: &str) -> Vec<&str> {
    let quote = text.lines().rfind(|l| l.starts_with("> ")).unwrap_or("");
    quote.split('`').skip(1).step_by(2).collect()
}

/// Err when `text` claims nothing about the block, or something that no output line shows.
fn judge(text: &str, block: &str) -> Result<(), String> {
    let claims = claims(text);
    if claims.is_empty() {
        return Err("a block has no claim".into());
    }
    let shows = |c: &str| block.lines().any(|l| !l.starts_with("$ ") && l.contains(c));
    match claims.into_iter().find(|c| !shows(c)) {
        Some(c) => Err(format!("the lesson says `{c}`, the demo does not show it")),
        None => Ok(()),
    }
}

/// Run a demo and write it again with the real output.
fn replay(demo: &str) -> Result<String, String> {
    let (_, tag) = demo.split_once("Runs at tag `").ok_or("no tag is named")?;
    let commands: Vec<&str> = demo.lines().filter_map(|l| l.strip_prefix("$ ")).collect();
    let mut outputs = run(&commands, tag.split('`').next().unwrap_or(tag)).into_iter();
    let mut parts = demo.split(FENCE);
    let mut text = parts.next().unwrap_or_default();
    let mut fresh = text.to_string();
    for part in parts {
        let (old, after) = part.split_once("\n```\n").ok_or("a block has no end")?;
        let block: String = old
            .lines()
            .filter(|l| l.starts_with("$ "))
            .map(|c| format!("{c}\n{}", outputs.next().unwrap_or_default()))
            .collect();
        judge(text, &block)?;
        fresh += &format!("{FENCE}{block}```\n{after}");
        text = after;
    }
    Ok(fresh)
}

/// The recorded demo is what a run prints today.
fn check(demo: &str) -> Result<(), String> {
    let fresh = replay(demo)?;
    match fresh
        .lines()
        .zip(demo.lines())
        .find(|(new, old)| new != old)
    {
        Some((new, old)) => Err(format!("recorded: {old}\nprinted:  {new}")),
        None if fresh.lines().count() != demo.lines().count() => Err("a line is missing".into()),
        None => Ok(()),
    }
}

fn read(name: &str) -> String {
    std::fs::read_to_string(Path::new("demos").join(name)).unwrap()
}

#[test]
fn every_demo_prints_what_its_file_says() {
    let mut seen = 0;
    for entry in std::fs::read_dir("demos").unwrap() {
        let path = entry.unwrap().path();
        let demo = std::fs::read_to_string(&path).unwrap();
        if std::env::var_os("UPDATE_DEMOS").is_some() {
            std::fs::write(&path, replay(&demo).unwrap()).unwrap();
        } else if let Err(why) = check(&demo) {
            panic!("{}: {why}", path.display());
        }
        seen += 1;
    }
    assert!(seen > 0, "no demo was run");
}

#[test]
fn a_changed_demo_is_refused() {
    let good = read("l11-measure.md");
    for (from, to) in [
        ("\nrefusals=0\n", "\nrefusals=3\n"), // a wrong recorded output
        ("\nexit=2\n", "\n"),                 // an output line left out
        ("(`refusals=1`", "(`refusals=2`"),   // the lesson says something else
        ("git push --force\"}}'", "ls\"}}'"), // another command
        ("zero, and that is your baseline. (`refusals=0`)", "zero."), // a claim without proof
    ] {
        let bad = good.replacen(from, to, 1);
        assert_ne!(bad, good, "the fault {from:?} was not planted");
        assert!(check(&bad).is_err(), "not refused: {from:?} -> {to:?}");
    }
}
