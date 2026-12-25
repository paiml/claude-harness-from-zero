//! A parcel never runs into a still thing or into another parcel, and no still thing hangs in the air.

use harness_sim::hall::{hall, Blocks};
use harness_sim::motion::{picture, HATCH, HOLDS, ROUND, SIZE, START};

type Block = ([f32; 3], [f32; 3]);

/// Do these two blocks, each with its middle and its size, share more than a hair?
fn touch((a, size): Block, (b, other): Block) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() + 0.004 < (size[i] + other[i]) / 2.)
}

fn blocks() -> Vec<Block> {
    let places = |b: &Blocks| b.places.iter().map(|p| (*p, b.size)).collect::<Vec<_>>();
    hall().iter().flat_map(places).collect()
}

#[test]
fn a_parcel_has_a_free_way() {
    let refused = [false, true, true, true, false, true, true, true];
    let mut still = blocks();
    // The blocks of the two houses are the only ones on the way before its start and after its end.
    still.retain(|(p, _)| (START..HATCH).contains(&p[0]) || p[2] < -2.);
    for step in 0..(refused.len() as f32 * ROUND * 50.) as usize {
        let time = step as f32 / 50.;
        let parcels = picture(&refused, time).parcels;
        for (n, one) in parcels.iter().enumerate() {
            for other in &still {
                let hit = touch((one.place, SIZE), *other);
                assert!(!hit, "at {time}: {one:?} and {other:?}");
            }
            for other in &parcels[..n] {
                let both = ((one.place, SIZE), (other.place, SIZE));
                assert!(!touch(both.0, both.1), "at {time}: {one:?} and {other:?}");
            }
        }
    }
    let last = picture(&refused, 100.).parcels;
    assert!(last.len() == HOLDS && last.iter().all(|p| p.place[2] > 2.75));
}

#[test]
fn nothing_hangs_in_the_air() {
    // First the blocks on the floor, then all that touch one of them, and so on.
    let near = |one: &Block, other: &Block| touch((one.0, one.1.map(|s| s + 0.02)), *other);
    let (mut held, mut open): (Vec<Block>, Vec<Block>) = blocks()
        .into_iter()
        .partition(|(p, size)| p[1] - size[1] / 2. <= 0.001);
    let mut n = 0;
    while n < held.len() {
        let (more, rest) = open.into_iter().partition(|one| near(&held[n], one));
        open = rest;
        held.extend::<Vec<Block>>(more);
        n += 1;
    }
    assert!(open.is_empty(), "these hang in the air: {open:?}");
    assert!(held.len() > 50, "this is not the whole hall");
}
