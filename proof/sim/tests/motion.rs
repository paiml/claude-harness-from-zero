//! The pictures of the scene, moment by moment.

use harness_sim::motion::{picture, Picture, HATCH, READ, RIDE, ROUND, START};

/// Four commands; the second and the third are refused.
const REFUSED: [bool; 4] = [false, true, true, false];

fn at(time: f32) -> Picture {
    picture(&REFUSED, time)
}

#[test]
fn a_refused_command_never_goes_in() {
    for step in 0..1200 {
        for parcel in at(step as f32 * 0.02).parcels {
            let [x, y, z] = parcel.place;
            let on_the_belt = z == 0. && (START..=HATCH).contains(&x);
            let in_the_tray = y < 1.55 && z > 2. && x < 0.;
            match (REFUSED[parcel.command], parcel.decided) {
                (true, true) => assert!(x < 0., "refused, but behind the gate: {parcel:?}"),
                _ => assert!(on_the_belt, "{parcel:?}"),
            }
            if parcel.command < at(step as f32 * 0.02).now {
                assert!(in_the_tray, "it must stay in the tray: {parcel:?}");
            }
        }
    }
    let last = at(100.);
    let left: Vec<usize> = last.parcels.iter().map(|p| p.command).collect();
    assert_eq!((last.refused, left), (2, vec![1, 2]));
    assert_ne!(last.parcels[0].place, last.parcels[1].place);
}

#[test]
fn the_hook_reads_before_it_decides() {
    let second = |t: f32| at(ROUND + t);
    let (rides, reads, done) = (RIDE / 2., RIDE + READ / 2., RIDE + READ + 0.5);
    assert_eq!([rides, reads, done].map(|t| second(t).now), [1, 1, 1]);
    assert_eq!(
        [rides, reads, done].map(|t| second(t).decided),
        [false, false, true]
    );
    assert_eq!([rides, reads, done].map(|t| second(t).refused), [0, 0, 1]);
    assert_eq!(
        [rides, reads, done].map(|t| second(t).beam.is_some()),
        [false, true, false]
    );
    assert_eq!(
        [rides, reads, done].map(|t| second(t).arm > 0.1),
        [false, false, true]
    );
    assert_eq!(at(done).arm, 0., "the arm does not push an allowed command");
}
