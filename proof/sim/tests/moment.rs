//! What the reader sees at a moment is what the hook did.

use harness_sim::moment::{moment, Parts, AMBER, GREEN, RED};
use harness_sim::motion::{picture, READ, RIDE, ROUND};
use proof_stage::paint::Item;

/// Command 0 goes on, command 1 is refused, command 2 goes on.
const REFUSED: [bool; 3] = [false, true, false];

/// The shapes have the numbers 1 to 9, and the pictures the numbers from 10 on.
fn parts() -> Parts {
    let pairs = |first: usize| (0..3).map(|n| [first + 2 * n, first + 2 * n + 1]).collect();
    let mut p = Parts::default();
    (p.papers, p.displays, p.boards) = (pairs(10), pairs(20), vec![30, 31]);
    [p.parcel, p.label, p.roller, p.lamp, p.ray] = [1, 2, 3, 4, 5];
    [p.head, p.rod, p.display, p.board] = [6, 7, 8, 9];
    p
}

/// All items with this shape at this second.
fn seen(shape: usize, time: f32) -> Vec<Item> {
    let (items, _) = moment(&parts(), &REFUSED, &picture(&REFUSED, time), time);
    items.into_iter().filter(|i| i.shape == shape).collect()
}

fn pictures(shape: usize, time: f32) -> Vec<usize> {
    seen(shape, time)
        .iter()
        .filter_map(|i| i.paint.picture)
        .collect()
}

#[test]
fn lamps_and_signs_say_what_the_hook_did() {
    let decided = RIDE + READ + 0.1;
    for (time, color, papers, display, board) in [
        (0.1, AMBER, vec![10], 20, 30),
        (decided, GREEN, vec![11], 21, 30),
        (ROUND + 0.1, AMBER, vec![12], 22, 30),
        (ROUND + decided, RED, vec![13], 23, 31),
        (2. * ROUND + 0.1, AMBER, vec![13, 14], 24, 31),
    ] {
        let lamps = seen(4, time);
        assert!(
            lamps.len() == 2 && lamps.iter().all(|l| l.paint.color == color),
            "{time}"
        );
        assert_eq!(pictures(2, time), papers, "{time}");
        assert_eq!(
            (pictures(8, time), pictures(9, time)),
            (vec![display], vec![board]),
            "{time}"
        );
        let (_, lights) = moment(&parts(), &REFUSED, &picture(&REFUSED, time), 0.);
        let strongest = |c: [f32; 3]| (0..3).max_by(|a, b| c[*a].total_cmp(&c[*b]));
        assert_eq!(strongest(lights[0].color), strongest(color), "{time}");
    }
    assert_eq!(pictures(2, 100.), [13], "the refused one keeps its paper");
}

#[test]
fn the_ray_reads_and_the_arm_pushes_only_a_refused_command() {
    let rays = [0.1, RIDE + 0.1, RIDE + READ + 0.1].map(|time| seen(5, time).len());
    assert_eq!(rays, [0, 1, 0]);
    let head = |time| seen(6, time)[0].place;
    let push = RIDE + READ + 0.8;
    assert_eq!(head(push), head(0.), "the first command goes on");
    assert_ne!(head(ROUND + push), head(0.), "the second one is pushed");
    let paper_is_on_its_parcel = |time| {
        let (parcels, papers) = (seen(1, time), seen(2, time));
        let apart = |(a, b): (&Item, &Item)| {
            (12..15)
                .map(|i| (a.place[i] - b.place[i]).abs())
                .sum::<f32>()
        };
        parcels.len() == papers.len() && parcels.iter().zip(&papers).all(|pair| apart(pair) < 0.9)
    };
    assert!((0..300).all(|step| paper_is_on_its_parcel(step as f32 * 0.05)));
}
