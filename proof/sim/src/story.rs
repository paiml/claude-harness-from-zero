//! What really happened: the commands, the answers and the times of one demo, read from the proof manifest.

use crate::motion::HOLDS;
use proof_stage::record::{record, Run};

pub const DEMO: &str = "sim-checkpoint";
pub const PRE: &str = "PreToolUse hook";
pub const STOP: &str = "Stop hook";

/// One time that the agent met a hook. `text` is its command or its last word, and `says` is what the lesson says.
/// The `exit` code 0 lets the agent go on, 2 refuses.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub hook: &'static str,
    pub text: String,
    pub says: String,
    pub exit: i32,
    /// What the hook sent back to the agent. Empty when it said nothing.
    pub answer: String,
    pub ms: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Story {
    pub events: Vec<Event>,
    pub log: Vec<String>,
    /// What the measure script counted: `refusals`, `pretooluse`, `stop`, and more.
    pub counts: Vec<(String, u64)>,
    pub from: String,
}

impl Story {
    /// Read the story. Err says what is missing or wrong; the scene then shows that sentence and nothing else.
    pub fn read(manifest: &str) -> Result<Story, String> {
        let read = record(manifest, DEMO)?;
        let mut story = Story::default();
        for step in &read.steps {
            for run in &step.runs {
                story.add(&step.says, run)?;
            }
        }
        story.from = read.from;
        story.check()
    }

    fn add(&mut self, says: &str, run: &Run) -> Result<(), String> {
        let lines = run.printed.lines();
        match run.run.as_str() {
            "cat .claude/refusals.log" => self.log = lines.map(String::from).collect(),
            "sh scripts/measure.sh" => self.counts = lines.filter_map(count).collect(),
            words => {
                if let Some((hook, text)) = hook_of(words) {
                    self.events.push(event(hook, text, says, run)?);
                }
            }
        }
        Ok(())
    }

    /// The refusals of the scene, the lines of the log and the numbers of the measure script must agree.
    fn check(self) -> Result<Story, String> {
        let red = self.events.iter().filter(|e| e.exit == 2);
        let red: Vec<&str> = red.map(|e| e.hook).collect();
        let (all, pre) = (red.len(), red.iter().filter(|hook| **hook == PRE).count());
        let same = |name: &str, n: usize| {
            let said = self.counts.iter().filter(|(word, _)| word == name);
            said.map(|(_, number)| *number).eq([n as u64]) // said once, and said right
        };
        let same = same("refusals", all) && same("pretooluse", pre) && same("stop", all - pre);
        if self.events.is_empty() || !same || self.log.len() != all {
            let seen = (red, &self.log, &self.counts);
            return Err(format!("the numbers do not agree: {seen:?}"));
        }
        if all > HOLDS {
            return Err(format!("{all} are refused, and the tray holds {HOLDS}"));
        }
        Ok(self)
    }
}

/// `sh try.sh '…'` hands a command to the first hook, `sh stop.sh …` says "I am done" to the second.
fn hook_of(run: &str) -> Option<(&'static str, &str)> {
    match run.split_once(".sh ")? {
        ("sh try", text) => Some((PRE, text.trim_matches('\''))),
        ("sh stop", _) => Some((STOP, "I am done")),
        _ => None,
    }
}

/// The last line of the output is the exit code of the hook, and the lines before it are its answer.
fn event(hook: &'static str, text: &str, says: &str, run: &Run) -> Result<Event, String> {
    let mut lines: Vec<&str> = run.printed.lines().collect();
    let exit = match lines.pop() {
        Some("exit=0") => 0,
        Some("exit=2") => 2,
        _ => return Err(format!("`{}` does not end with exit=0 or exit=2", run.run)),
    };
    Ok(Event {
        hook,
        text: text.into(),
        says: says.split(" (`").next().unwrap_or_default().into(),
        exit,
        answer: lines.join(" "),
        ms: run.ms,
    })
}

/// `stop=1` is a name and a number.
fn count(line: &str) -> Option<(String, u64)> {
    let (name, number) = line.split_once('=')?;
    Some((name.into(), number.parse().ok()?))
}
