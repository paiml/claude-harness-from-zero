//! A tiny task tracker: a library with a thin binary on top.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::io::Write;
use std::path::Path;

/// One task in the store.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub text: String,
    pub done: bool,
}

/// Everything that can go wrong.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The task text was empty.
    EmptyText,
    /// No task has this id.
    NotFound(u32),
    /// The id argument was not a number.
    BadId(String),
    /// The command line was not understood.
    Usage,
    /// The storage file could not be read, parsed or written.
    Storage(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::EmptyText => write!(f, "task text must not be empty"),
            Error::NotFound(id) => write!(f, "no task with id {id}"),
            Error::BadId(s) => write!(f, "not a task id: {s}"),
            Error::Usage => write!(f, "usage: tasks add <text> | list | done <id>"),
            Error::Storage(m) => write!(f, "storage error: {m}"),
        }
    }
}

impl std::error::Error for Error {}

/// The task store: an ordered list of tasks with increasing ids.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Store {
    pub tasks: Vec<Task>,
}

impl Store {
    /// Add a task and return its new id (ids start at 1 and never repeat).
    pub fn add(&mut self, text: &str) -> Result<u32, Error> {
        let text = text.trim();
        if text.is_empty() {
            return Err(Error::EmptyText);
        }
        let id = self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        self.tasks.push(Task {
            id,
            text: text.to_string(),
            done: false,
        });
        Ok(id)
    }

    /// Mark a task done.
    pub fn done(&mut self, id: u32) -> Result<(), Error> {
        match self.tasks.iter_mut().find(|t| t.id == id) {
            Some(t) => {
                t.done = true;
                Ok(())
            }
            None => Err(Error::NotFound(id)),
        }
    }

    /// Load from a JSON file; a missing file is an empty store.
    pub fn load(path: &Path) -> Result<Store, Error> {
        if !path.exists() {
            return Ok(Store::default());
        }
        let raw = std::fs::read_to_string(path).map_err(storage)?;
        serde_json::from_str(&raw).map_err(storage)
    }

    /// Save as pretty JSON.
    pub fn save(&self, path: &Path) -> Result<(), Error> {
        let raw = serde_json::to_string_pretty(self).map_err(storage)?;
        std::fs::write(path, raw).map_err(storage)
    }
}

/// Wrap any I/O or serialization failure as a storage error.
fn storage(e: impl fmt::Display) -> Error {
    Error::Storage(e.to_string())
}

fn say(out: &mut dyn Write, line: String) -> Result<(), Error> {
    writeln!(out, "{line}").map_err(storage)
}

fn cmd_add(
    store: &mut Store,
    words: &[String],
    path: &Path,
    out: &mut dyn Write,
) -> Result<(), Error> {
    let id = store.add(&words.join(" "))?;
    store.save(path)?;
    say(out, format!("added {id}"))
}

fn cmd_list(store: &Store, out: &mut dyn Write) -> Result<(), Error> {
    for t in &store.tasks {
        let mark = if t.done { "x" } else { " " };
        say(out, format!("{} [{}] {}", t.id, mark, t.text))?;
    }
    Ok(())
}

fn cmd_done(store: &mut Store, arg: &str, path: &Path, out: &mut dyn Write) -> Result<(), Error> {
    let id: u32 = arg.parse().map_err(|_| Error::BadId(arg.to_string()))?;
    store.done(id)?;
    store.save(path)?;
    say(out, format!("done {id}"))
}

/// Run one command line against the store file, writing results to `out`.
pub fn run(args: &[String], path: &Path, out: &mut dyn Write) -> Result<(), Error> {
    let (cmd, rest) = args.split_first().ok_or(Error::Usage)?;
    let mut store = Store::load(path)?;
    match (cmd.as_str(), rest) {
        ("add", [_, ..]) => cmd_add(&mut store, rest, path, out),
        ("list", []) => cmd_list(&store, out),
        ("done", [id]) => cmd_done(&mut store, id, path, out),
        _ => Err(Error::Usage),
    }
}
