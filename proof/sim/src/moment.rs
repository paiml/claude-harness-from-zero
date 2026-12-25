//! Everything that is on the stage at one moment: which shape, where, and in which colour. Nothing here draws.

use crate::hall::{STEEL, YELLOW};
use crate::motion::{Parcel, Picture, BELT, GATE, SIZE};
use proof_stage::math::{moved, mul, turned_x, turned_y, Mat4, Vec3};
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

fn item(shape: usize, place: Mat4, paint: Paint) -> Item {
    Item {
        shape,
        place,
        paint,
    }
}

fn at(shape: usize, place: Vec3, paint: Paint) -> Item {
    item(shape, moved(place), paint)
}

/// The colour of the gate, and how bright it is: it waits, it reads, it lets the command go on, or it refuses it.
fn signal(now: &Picture, refused: bool) -> (Vec3, f32) {
    match (now.decided, refused, now.beam) {
        (true, true, _) => (RED, 1.3),
        (true, false, _) => (GREEN, 1.3),
        (false, _, Some(_)) => (AMBER, 1.3),
        (false, _, None) => (AMBER, 0.35),
    }
}

/// The rollers under the belt. It was moving for `belt` seconds until now.
fn rollers(shape: usize, belt: f32) -> impl Iterator<Item = Item> {
    let lying = mul(&turned_x(FRAC_PI_2), &turned_y(belt * 7.7));
    let place = |n| moved([-7.9 + 0.62 * n as f32, BELT - 0.76, 0.]);
    (0..24).map(move |n| item(shape, mul(&place(n), &lying), STEEL))
}

/// Each parcel with its paper.
fn parcels(parts: &Parts, now: &Picture) -> Vec<Item> {
    let front = moved([0., 0., SIZE[2] / 2. + 0.007]);
    let both = |parcel: &Parcel| {
        let place = mul(&moved(parcel.place), &turned_x(parcel.lean));
        let paper = printed(parts.papers[parcel.command][parcel.decided as usize], 0.12);
        [
            item(parts.parcel, place, CARD),
            item(parts.label, mul(&place, &front), paper),
        ]
    };
    now.parcels.iter().flat_map(both).collect()
}

/// The gate at work: the arm, the two lamps, the display, and the ray while the hook reads.
fn gate(parts: &Parts, now: &Picture, (color, bright): (Vec3, f32)) -> Vec<Item> {
    let reach = -2.35 + 3.0 * now.arm;
    let lamp = |x| at(parts.lamp, [GATE + x, 4.95, 0.6], glow(color, bright));
    let display = printed(parts.displays[now.now][now.decided as usize], 1.1);
    let mut items = vec![
        at(parts.rod, [GATE, BELT, reach - 1.75], STEEL),
        at(parts.head, [GATE, BELT, reach], YELLOW),
        lamp(-2.3),
        lamp(2.3),
        at(parts.display, [GATE, 3.95, 0.86], display),
    ];
    items.extend(now.beam.map(|part| {
        let place = moved([GATE - 1.1 + 2.2 * part, BELT, 0.]);
        let mut paint = glow(AMBER, 1.6);
        paint.clear = 0.55;
        item(parts.ray, mul(&place, &turned_y(FRAC_PI_2)), paint)
    }));
    items
}

/// The things and the lamps at the moment `now`. `belt` is how long the belt was moving until now, in seconds; `refused`
/// says for each command whether the hook refused it.
pub fn moment(parts: &Parts, refused: &[bool], now: &Picture, belt: f32) -> (Vec<Item>, [Lamp; 4]) {
    let (color, bright) = signal(now, refused[now.now]);
    let mut items = parts.still.clone();
    items.extend(rollers(parts.roller, belt));
    items.extend(parcels(parts, now));
    items.extend(gate(parts, now, (color, bright)));
    let board = printed(parts.boards[now.refused], 0.9);
    items.push(at(parts.board, [4.2, 3.9, -4.], board));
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
