//! Every demo in `demos/` runs for real, in a fresh clone at its lesson tag, and must print what its file says.
//! A demo file has one form: a title, the line that names the tag, and steps. A step is a quote (what the lesson
//! says) and a `console` block (the commands and their recorded output). Each `code` word of the quote must stand in
//! that output. After a wanted change: `UPDATE_DEMOS=1 cargo test --test demos every_demo`.

use std::process::{Command, Stdio};

/// Does this line belong to the form of the file? Then no output may look like it.
fn is_mark(line: &str) -> bool {
    let marks = ["```", "~~~", ">", "$ "];
    marks.iter().any(|m| line.trim_start().starts_with(m))
}

/// One step: a quote of one line with a claim, and a block that starts with a command.
fn step(part: &str) -> Option<(&str, &str)> {
    let (quote, rest) = part.split_once("\n\n```console\n")?;
    let block = rest.strip_suffix("\n```")?;
    let plain = |l: &str| l.starts_with("$ ") || !is_mark(l);
    let claims = quote.contains('`') && !quote.contains('\n');
    let good = claims && block.starts_with("$ ") && block.lines().all(plain);
    good.then_some((quote, block))
}

/// Run the commands in one shell, in a clone at `tag`. Returns what each one prints.
fn run<'a>(commands: impl Iterator<Item = &'a str>, tag: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let repo = env!("CARGO_MANIFEST_DIR");
    let start = format!("git clone -q -b {tag} '{repo}' harness && cd harness || exit");
    let script = commands.fold(start, |s, c| s + &format!("\nprintf '\\036'\n{c}"));
    let script = format!("exec 2>&1; export HOME=\"$PWD\"\n{script}\nprintf '\\036'");
    let clean = ["-i", "PATH=/usr/bin:/bin", "LC_ALL=C", "TZ=UTC", "sh", "-c"];
    let mut shell = Command::new("env");
    shell.args(clean).arg(script).current_dir(&dir);
    let out = shell.stdin(Stdio::null()).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let mut parts: Vec<_> = text.split('\u{1e}').map(hide_times).collect();
    parts.pop();
    parts.into_iter().skip(1).collect()
}

/// `2026-01-31T12:00:00Z` becomes `<time>`: a time is the only thing that may differ.
fn hide_times(text: &str) -> String {
    let fits = |(c, p): (u8, &u8)| (*p == b'd' && c.is_ascii_digit()) || c == *p;
    let is_time = |w: &str| w.bytes().zip(b"dddd-dd-ddTdd:dd:ddZ").all(fits);
    let words = text.split_inclusive(['\t', ' ', '\n']);
    let hidden = words.map(|w| match w.get(..20) {
        Some(t) if is_time(t) => format!("<time>{}", &w[20..]),
        _ => w.to_string(),
    });
    hidden.collect()
}

/// Does an output line hold `claim` as whole words? `commits=1` is not in `commits=12`.
fn shows(block: &str, claim: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || "_-".contains(c);
    let whole = |l: &str, i| !l[..i].ends_with(word) && !l[i + claim.len()..].starts_with(word);
    let output = block.lines().filter(|l| !l.starts_with("$ "));
    let mut found = output.flat_map(|l| l.match_indices(claim).map(move |(i, _)| (l, i)));
    !claim.is_empty() && found.any(|(l, i)| whole(l, i))
}

/// Write one step again with what its commands really print. Err when a claim of the quote is not in there.
fn record(quote: &str, old: &str, new: &mut dyn Iterator<Item = String>) -> Result<String, String> {
    let mut block = String::new();
    for command in old.lines().filter(|l| l.starts_with("$ ")) {
        let out = new.next().ok_or("the shell stopped early (no tags?)")?;
        if out.lines().any(is_mark) || !(out.is_empty() || out.ends_with('\n')) {
            return Err(format!("this output does not fit in the file: {out}"));
        }
        block += &format!("{command}\n{out}");
    }
    let mut claims = quote.split('`').skip(1).step_by(2);
    match claims.find(|c| !shows(&block, c)) {
        Some(c) => Err(format!("the lesson says `{c}`, the demo does not show it")),
        None => Ok(format!("\n\n> {quote}\n\n```console\n{block}```")),
    }
}

/// Run a demo and write it again with the real output. Err when the form is not kept.
fn replay(demo: &str) -> Result<String, String> {
    let mut parts = demo.strip_suffix('\n').unwrap_or("").split("\n\n> ");
    let head = parts.next().unwrap_or("");
    let title = head.lines().next().unwrap_or("");
    let tag = head.split('`').nth(1).unwrap_or("");
    let intro = format!("{title}\n\nRuns at tag `{tag}`. To type it yourself: `git checkout {tag}` in a fresh clone, then the lines after each `$`.");
    let form = |p| step(p).ok_or(format!("not one quote and one block: {p}"));
    let steps = parts.map(form).collect::<Result<Vec<_>, _>>()?;
    if !title.starts_with("# Lesson ") || head != intro || steps.is_empty() {
        return Err("this is not a title, a tag and steps".into());
    }
    let all = steps.iter().flat_map(|(_, b)| b.lines());
    let mut outputs = run(all.filter_map(|l| l.strip_prefix("$ ")), tag).into_iter();
    let mut fresh = head.to_string();
    for (quote, block) in steps {
        fresh += &record(quote, block, &mut outputs)?;
    }
    Ok(fresh + "\n")
}

/// The recorded demo is, letter by letter, what a run prints today.
fn check(demo: &str) -> Result<(), String> {
    let fresh = replay(demo)?;
    let mut lines = fresh.lines().zip(demo.lines());
    let first = lines.find(|(new, old)| new != old);
    let why = format!("first difference (printed, recorded): {first:?}");
    (fresh == demo).then_some(()).ok_or(why)
}

#[test]
fn every_demo_prints_what_its_file_says() {
    let dir = std::fs::read_dir("demos").unwrap();
    let files = dir.map(|f| f.unwrap().path());
    let shown = files.filter(|p| !p.to_string_lossy().contains("/."));
    for path in shown {
        let mut demo = std::fs::read_to_string(&path).unwrap();
        if std::env::var("UPDATE_DEMOS").is_ok_and(|v| v == "1") {
            demo = replay(&demo).unwrap();
            std::fs::write(&path, &demo).unwrap();
        }
        assert_eq!(check(&demo), Ok(()), "{}", path.display());
    }
}

#[test]
fn a_changed_demo_is_refused() {
    let good = include_str!("../demos/l11-measure.md");
    assert_eq!(check(good), Ok(()));
    let (head, form) = (
        "not a title, a tag and steps",
        "not one quote and one block",
    );
    for (from, to, why) in [
        ("\nrefusals=0\n", "\nrefusals=3\n", "\"refusals=3\""),
        ("\nexit=2\n", "\n", "(\"exit=2\", \"```\")"),
        ("(`refusals=0`", "(`fusals=0`", "says `fusals=0`"),
        ("(`refusals=0`)", "(`commits=1`)", "says `commits=1`"), // it prints commits=12
        ("(`refusals=0`)", "(``refusals=9``)", "says ``"),
        ("(`refusals=0`)", "", form),
        ("git push --force\"}}'", "ls\"}}'", "says `\"git push"),
        ("$ git log", "$ printf x; true", "does not fit"),
        ("$ git log", "$ echo '> 9'; true", "does not fit"),
        ("$ git log", "$ exit; true", "the shell stopped early"),
        ("`L11`", "`L99`", head),
        ("# Lesson", "Lesson", head),
        ("(`refusals=0`)", "(`scripts/measure.sh`)", "says `scripts"),
        ("each `$`.", "each `$`.\n\n~~~\nrefusals=9\n~~~", head),
        ("> You run the", "> `refusals=9`\n> You run the", form),
        ("> The log", "> `refusals=9`\n\n> The log", form),
        ("```\n\n> Now", "```\n> Now", form),
        ("```\n\n> Now", "```\n\n\n> Now", form),
        ("```\n\n> Now", "```\n\nrefusals=9\n\n> Now", form),
        ("```console", "```sh", form),
    ] {
        let bad = good.replacen(from, to, 1);
        assert_ne!(bad, good, "the fault {to:?} was not planted");
        let said = check(&bad).expect_err(to);
        assert!(said.contains(why), "{to:?} was refused, but for: {said}");
    }
    for end in ["\n", "\n> `refusals=9`\n", "refusals=9\n"] {
        let bad = format!("{good}{end}");
        assert!(check(&bad).is_err(), "not refused: {end}");
    }
    let title = &good[..good.find("\n>").unwrap()];
    assert!(check(title).unwrap_err().contains(head));
}
