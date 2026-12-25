//! A parcel never runs into a still thing or into another parcel. Only the two houses may hold one.

use harness_sim::hall::{hall, Blocks};
use harness_sim::motion::{picture, HATCH, ROUND, SIZE, START};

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
    let still = blocks();
    let still = still.iter().filter(|(p, _)| p[0] > START && p[0] < HATCH);
    let still: Vec<&Block> = still.collect();
    for step in 0..(refused.len() as f32 * ROUND * 20.) as usize {
        let time = step as f32 / 20.;
        let parcels = picture(&refused, time).parcels;
        for (n, one) in parcels.iter().enumerate() {
            for other in &still {
                assert!(
                    !touch((one.place, SIZE), **other),
                    "at {time}: {one:?} and {other:?}"
                );
            }
            for other in &parcels[..n] {
                let both = ((one.place, SIZE), (other.place, SIZE));
                assert!(!touch(both.0, both.1), "at {time}: {one:?} and {other:?}");
            }
        }
    }
    let last = picture(&refused, 100.).parcels;
    assert_eq!(last.len(), 6, "all refused ones lie in the tray");
}

#[test]
fn nothing_hangs_in_the_air() {
    let all = blocks();
    for (n, one) in all.iter().enumerate() {
        let on_the_floor = one.0[1] - one.1[1] / 2. < 0.1;
        let near = (one.0, one.1.map(|s| s + 0.1));
        let held = |(m, other): (usize, &Block)| m != n && touch(near, *other);
        assert!(on_the_floor || all.iter().enumerate().any(held), "{one:?}");
    }
}
