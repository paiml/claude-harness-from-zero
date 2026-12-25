//! Everything that is on the stage at one moment: which shape, where, and in which colour. Nothing here draws.

use crate::hall::{STEEL, YELLOW};
use crate::motion::{Picture, BELT, GATE, SIZE};
use proof_stage::math::{moved, mul, turned_x, turned_y, Vec3};
use proof_stage::paint::{Item, Lamp, Paint};
use std::f32::consts::FRAC_PI_2;

const CARD: Paint = Paint::new([0.24, 0.145, 0.07], 0.85, 0.);
pub const AMBER: Vec3 = [1., 0.38, 0.];
pub const GREEN: Vec3 = [0.02, 0.8, 0.14];
pub const RED: Vec3 = [1., 0.03, 0.02];

/// The numbers of the shapes and of the pictures on the graphics card.
#[derive(Debug, Clone, Default)]
pub struct Parts {
    pub parcel: usize,
    pub label: usize,
    pub roller: usize,
    pub lamp: usize,
    pub ray: usize,
    pub head: usize,
    pub rod: usize,
    pub display: usize,
    pub board: usize,
    /// For each command the picture before and after the hook has decided.
    pub papers: Vec<[usize; 2]>,
    pub displays: Vec<[usize; 2]>,
    /// For each count of refusals its picture.
    pub boards: Vec<usize>,
    /// The things that never move.
    pub still: Vec<Item>,
}

fn glow(color: Vec3, strength: f32) -> Paint {
    let mut paint = Paint::new(color, 0.4, 0.);
    paint.glow = strength;
    paint
}

/// A surface with a picture that gives a little light by itself.
pub fn printed(picture: usize, strength: f32) -> Paint {
    let mut paint = Paint::new([0.02, 0.02, 0.02], 0.7, 0.);
    (paint.picture, paint.glow) = (Some(picture), strength);
    paint
}

/// The things and the lamps at the moment `now`. `belt` is how long the belt was moving until now, in seconds; `refused`
/// says for each command whether the hook refused it.
pub fn moment(parts: &Parts, refused: &[bool], now: &Picture, belt: f32) -> (Vec<Item>, [Lamp; 4]) {
    let mut items = parts.still.clone();
    let mut put = |shape, place, paint| {
        items.push(Item {
            shape,
            place,
            paint,
        })
    };
    let lying = mul(&turned_x(FRAC_PI_2), &turned_y(belt * 7.7));
    for n in 0..24 {
        let place = moved([-7.9 + 0.62 * n as f32, BELT - 0.76, 0.]);
        put(parts.roller, mul(&place, &lying), STEEL);
    }
    for parcel in &now.parcels {
        let place = mul(&moved(parcel.place), &turned_x(parcel.lean));
        put(parts.parcel, place, CARD);
        let paper = parts.papers[parcel.command][parcel.decided as usize];
        let front = moved([0., 0., SIZE[2] / 2. + 0.007]);
        put(parts.label, mul(&place, &front), printed(paper, 0.12));
    }
    let reach = -2.35 + 3.0 * now.arm;
    put(parts.rod, moved([GATE, BELT, reach - 1.75]), STEEL);
    put(parts.head, moved([GATE, BELT, reach]), YELLOW);
    let color = match (now.decided, refused[now.now]) {
        (true, true) => RED,
        (true, false) => GREEN,
        _ => AMBER,
    };
    let bright = match (now.beam, now.decided) {
        (None, false) => 0.35,
        _ => 1.3,
    };
    let paint = glow(color, bright);
    for x in [-2.3, 2.3] {
        put(parts.lamp, moved([GATE + x, 4.95, 0.6]), paint);
    }
    let display = parts.displays[now.now][now.decided as usize];
    put(
        parts.display,
        moved([GATE, 3.95, 0.86]),
        printed(display, 1.1),
    );
    let board = parts.boards[now.refused];
    put(parts.board, moved([4.2, 3.9, -4.]), printed(board, 0.9));
    if let Some(part) = now.beam {
        let place = moved([GATE - 1.1 + 2.2 * part, BELT, 0.]);
        let mut paint = glow(AMBER, 1.6);
        paint.clear = 0.55;
        put(parts.ray, mul(&place, &turned_y(FRAC_PI_2)), paint);
    }
    let light = color.map(|c| c * bright * 7.);
    let lamp = |place, color| Lamp { place, color };
    let lamps = [
        lamp([GATE, 4.6, 2.4], light),
        lamp([GATE, 1.9, 1.1], light.map(|c| c * 0.25)),
        lamp([4.2, 3.9, -2.4], [2.6, 2.2, 1.6]),
        lamp([7.4, 1.6, 0.], [0.5, 2.4, 0.9]),
    ];
    (items, lamps)
}
