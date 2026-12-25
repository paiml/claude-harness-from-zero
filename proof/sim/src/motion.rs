//! Where everything is at a moment. This file knows no graphics: the same time always gives the same picture.

/// Seconds for one command: it rides in, the hook reads it, it goes on or it is pushed out, and then a short rest.
/// They are whole eighths: a computer holds these without rounding, so `n * ROUND` is the exact start of command `n`.
pub const RIDE: f32 = 1.5;
pub const READ: f32 = 1.125;
pub const LEAVE: f32 = 1.75;
pub const ROUND: f32 = RIDE + READ + LEAVE + 0.5;

/// Where a parcel starts, is read, and goes in; and how high it rides.
pub const START: f32 = -7.6;
pub const GATE: f32 = -2.45;
pub const HATCH: f32 = 7.2;
pub const BELT: f32 = 1.55;
/// How wide, high and deep a parcel is, and how far it is from one to the next in the tray.
pub const SIZE: [f32; 3] = [2.3, 1.15, 1.25];
pub const COLUMN: f32 = 2.4;
/// The tray holds so many: a parcel for a third layer would touch the display.
pub const HOLDS: usize = 6;

/// One command as a parcel. `lean` is its angle in radians while it falls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parcel {
    pub command: usize,
    pub place: [f32; 3],
    pub lean: f32,
    /// Has the hook decided? Then the label shows the exit code.
    pub decided: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    /// The command that is at the gate now.
    pub now: usize,
    pub decided: bool,
    /// From 0 to 1 while the hook reads.
    pub beam: Option<f32>,
    /// How far the arm is out, from 0 to 1.
    pub arm: f32,
    pub parcels: Vec<Parcel>,
    /// How many commands were refused until now.
    pub refused: usize,
}

fn soft(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn between(a: f32, b: f32, part: f32) -> f32 {
    a + (b - a) * part
}

/// The place of the refused parcel number `n` in the tray: left, right, then the middle, where each new one comes over the
/// edge; then the next layer.
fn tray(n: usize) -> [f32; 3] {
    let (column, layer) = ([-COLUMN, COLUMN, 0.][n % 3], (n / 3) as f32);
    [GATE + column, 0.63 + (SIZE[1] + 0.01) * layer, 3.7]
}

/// The picture `time` seconds after the start. `refused` says for each command whether the hook refused it; there is at
/// least one command, and at most `HOLDS` are refused. After the last one the picture stays.
pub fn picture(refused: &[bool], time: f32) -> Picture {
    let time = time.max(0.);
    let now = ((time / ROUND) as usize).min(refused.len() - 1);
    let t = time - now as f32 * ROUND;
    let decided = t >= RIDE + READ;
    let before = |n: usize| refused[..n].iter().filter(|r| **r).count();
    let old = (0..now).filter(|n| refused[*n]).map(|command| Parcel {
        command,
        place: tray(before(command)),
        lean: 0.,
        decided: true,
    });
    let mut parcels: Vec<Parcel> = old.collect();
    let (mut place, mut lean, mut arm) = ([GATE, BELT, 0.], 0., 0.);
    let leave = (t - RIDE - READ) / LEAVE;
    if !decided {
        place[0] = between(START, GATE, soft(t / RIDE));
    } else if refused[now] {
        let [x, y, z] = tray(before(now));
        let (push, fall) = (soft(leave * 1.6), soft(leave * 1.6 - 0.6));
        // For an upper layer it is lifted before it is over the others.
        let height = if y > BELT { soft(leave * 2.7) } else { fall };
        place = [between(GATE, x, fall), between(BELT, y, height), z * push];
        lean = 0.5 * (std::f32::consts::PI * fall).sin();
        arm = (std::f32::consts::PI * soft(leave)).sin();
    } else {
        place[0] = between(GATE, HATCH, soft(leave));
    }
    if refused[now] || leave < 1. {
        parcels.push(Parcel {
            command: now,
            place,
            lean,
            decided,
        });
    }
    let beam = (t >= RIDE && !decided).then_some((t - RIDE) / READ);
    let refused = before(now + decided as usize);
    Picture {
        now,
        decided,
        beam,
        arm,
        parcels,
        refused,
    }
}
