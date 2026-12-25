//! The still things: the belt, the gate, the tray, the two houses, the wall and the feet of the log board. Only blocks,
//! so a test can ask whether a parcel runs into one of them.

use crate::motion::{BELT, COLUMN, GATE, SIZE};
use proof_stage::math::Vec3;
use proof_stage::paint::Paint;

pub const STEEL: Paint = Paint::new([0.34, 0.35, 0.37], 0.36, 0.9);
pub const YELLOW: Paint = Paint::new([0.85, 0.42, 0.02], 0.42, 0.1);
const DARK: Paint = Paint::new([0.045, 0.047, 0.052], 0.5, 0.35);
const WALL: Paint = Paint::new([0.05, 0.053, 0.06], 0.7, 0.1);
const RUBBER: Paint = Paint::new([0.018, 0.018, 0.02], 0.85, 0.);
const WOOD: Paint = Paint::new([0.13, 0.065, 0.03], 0.55, 0.);

/// Blocks of one size and paint, with round edges, each with its middle at one of `places`.
#[derive(Debug, Clone, PartialEq)]
pub struct Blocks {
    pub size: Vec3,
    pub edge: f32,
    pub paint: Paint,
    pub places: Vec<Vec3>,
}

/// The same thing twice, `apart` to the left and to the right of `middle`.
fn pair([x, y, z]: Vec3, apart: f32) -> Vec<Vec3> {
    vec![[x - apart, y, z], [x + apart, y, z]]
}

pub fn hall() -> Vec<Blocks> {
    let block = |size, edge, paint, places| Blocks {
        size,
        edge,
        paint,
        places,
    };
    let along = |xs: &[f32], y, z: &[f32]| -> Vec<Vec3> {
        let places = xs.iter().flat_map(|&x| z.iter().map(move |&z| [x, y, z]));
        places.collect()
    };
    let top = BELT - SIZE[1] / 2.;
    let tray = 1.5 * COLUMN + 0.15;
    let panels: Vec<f32> = (0..8).map(|n| -14. + 4. * n as f32).collect();
    let ribs: Vec<f32> = (0..9).map(|n| -16. + 4. * n as f32).collect();
    vec![
        // The belt, its two rails and its legs.
        block(
            [14.6, 0.05, 1.5],
            0.02,
            RUBBER,
            vec![[-0.8, top - 0.03, 0.]],
        ),
        block(
            [14.8, 0.2, 0.1],
            0.03,
            STEEL,
            along(&[-0.8], top - 0.1, &[-0.84, 0.84]),
        ),
        block(
            [0.14, 0.84, 0.1],
            0.03,
            STEEL,
            along(&[-7.4, -4.4, 1.6, 4.8], 0.42, &[-0.8, 0.8]),
        ),
        // The gate: two posts with yellow rings, the housing of the display with two arms, and the box of the pusher.
        block(
            [0.42, 3.3, 0.42],
            0.06,
            DARK,
            pair([GATE, 1.65, -1.45], 2.3),
        ),
        block(
            [0.46, 0.12, 0.46],
            0.03,
            YELLOW,
            pair([GATE, 0.5, -1.45], 2.3),
        ),
        block(
            [0.46, 0.12, 0.46],
            0.03,
            YELLOW,
            pair([GATE, 2.6, -1.45], 2.3),
        ),
        block([5.5, 1.6, 0.5], 0.08, DARK, vec![[GATE, 3.95, 0.6]]),
        block([0.3, 0.3, 2.3], 0.05, STEEL, pair([GATE, 3.6, -0.5], 2.3)),
        block([1.9, 1.0, 1.1], 0.08, DARK, vec![[GATE, 1.45, -3.6]]),
        block([1.2, 0.95, 0.9], 0.05, STEEL, vec![[GATE, 0.47, -3.6]]),
        // The tray for the refused commands.
        block([2. * tray, 0.1, 1.9], 0.03, WOOD, vec![[GATE, 0., 3.7]]),
        block([2. * tray, 0.4, 0.1], 0.03, WOOD, vec![[GATE, 0.15, 2.75]]),
        block([2. * tray, 0.24, 0.1], 0.03, WOOD, vec![[GATE, 0.07, 4.65]]),
        block([0.1, 0.4, 1.9], 0.03, WOOD, pair([GATE, 0.15, 3.7], tray)),
        // Left the house where the commands come from, right the one where the allowed ones go in.
        block([1.7, 2.7, 2.6], 0.08, DARK, vec![[-8.3, 1.35, 0.]]),
        block([2.4, 0.5, 2.8], 0.08, DARK, vec![[7.6, 2.55, 0.]]),
        block(
            [2.4, 2.4, 0.5],
            0.08,
            DARK,
            along(&[7.6], 1.2, &[-1.15, 1.15]),
        ),
        block([0.3, 2.4, 1.9], 0.02, RUBBER, vec![[8.6, 1.2, 0.]]),
        // The wall with its ribs and a rail, and the cable from the gate to the log board.
        block([3.94, 11., 0.3], 0.05, WALL, along(&panels, 5.5, &[-7.2])),
        block([0.22, 11., 0.36], 0.04, STEEL, along(&ribs, 5.5, &[-7.])),
        block([32., 0.3, 0.5], 0.04, DARK, vec![[0., 0.15, -6.95]]),
        block([0.1, 0.1, 3.2], 0.03, RUBBER, vec![[GATE + 2.3, 4.4, -2.9]]),
        block(
            [2.2, 0.1, 0.1],
            0.03,
            RUBBER,
            vec![[GATE + 3.3, 4.4, -4.45]],
        ),
        // The log board on two feet.
        block([6.3, 3.3, 0.18], 0.06, DARK, vec![[4.2, 3.9, -4.1]]),
        block([0.16, 2.4, 0.16], 0.04, STEEL, pair([4.2, 1.2, -4.1], 2.2)),
        block([0.9, 0.1, 1.1], 0.04, STEEL, pair([4.2, 0.05, -4.1], 2.2)),
    ]
}
