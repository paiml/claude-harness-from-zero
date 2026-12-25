//! The clock of the story: the buttons set it, and each picture asks it for the time.

use crate::motion::{LEAVE, READ, RIDE, ROUND};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clock {
    /// The second of the story that is shown.
    pub time: f32,
    /// It runs until this second and rests there.
    until: f32,
    commands: usize,
    calm: bool,
}

/// The second in which command `n` is over.
fn over(n: usize) -> f32 {
    n as f32 * ROUND + RIDE + READ + LEAVE
}

impl Clock {
    /// `commands` is 1 or more. `calm`: the reader wants less motion, so nothing moves by itself. The clock then starts
    /// with the first command over, and `next` goes to the end of each next one.
    pub fn new(commands: usize, calm: bool) -> Clock {
        let last = over(commands - 1);
        let (time, until) = if calm { (over(0), over(0)) } else { (0., last) };
        Clock {
            time,
            until,
            commands,
            calm,
        }
    }

    /// Time goes on, `seconds` later.
    pub fn go(&mut self, seconds: f32) {
        self.time = (self.time + seconds).min(self.until);
    }

    /// The first button: stop, go on, or begin again when all is shown.
    pub fn play_or_pause(&mut self) {
        let last = over(self.commands - 1);
        if self.time < self.until {
            self.until = self.time;
        } else {
            self.time = if self.time < last { self.time } else { 0. };
            self.until = last;
        }
    }

    /// The second button: the command after the one at the gate, from its start to its end. After the last the first.
    pub fn next(&mut self) {
        let now = (self.time / ROUND) as usize + 1;
        let now = if now < self.commands { now } else { 0 };
        self.until = over(now);
        self.time = if self.calm {
            self.until
        } else {
            now as f32 * ROUND
        };
    }

    /// The third button: all from the beginning.
    pub fn again(&mut self) {
        self.time = 0.;
        self.until = over(self.commands - 1);
    }
}
