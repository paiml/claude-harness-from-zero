//! The pictures of the scene, moment by moment.

use harness_sim::motion::*;

/// Four commands; the second and the third are refused.
const REFUSED: [bool; 4] = [false, true, true, false];

fn at(time: f32) -> Picture {
    picture(&REFUSED, time)
}

#[test]
fn a_refused_command_never_goes_in() {
    for step in 0..1200 {
        let now = at(step as f32 * 0.02);
        for parcel in &now.parcels {
            let [x, y, z] = parcel.place;
            let on_the_belt = z == 0. && (START..=HATCH).contains(&x);
            let over_the_tray = z > 0. && (x - GATE).abs() < COLUMN + 0.01;
            let in_the_tray = over_the_tray && y < 1.55 && z > 2.;
            assert!(on_the_belt || REFUSED[parcel.command], "{parcel:?}");
            assert!(in_the_tray || parcel.command == now.now, "{parcel:?}");
            let not_in = over_the_tray || (on_the_belt && x <= GATE);
            assert!(not_in || !REFUSED[parcel.command], "{parcel:?}");
        }
    }
    let last = at(100.);
    let left: Vec<usize> = last.parcels.iter().map(|p| p.command).collect();
    assert_eq!((last.now, last.refused, left), (3, 2, vec![1, 2]));
    assert_ne!(last.parcels[0].place, last.parcels[1].place);
}

#[test]
fn no_parcel_jumps_and_only_the_hatch_takes_one_away() {
    let way = |a: &Parcel, b: &Parcel| (0..3).map(|i| (a.place[i] - b.place[i]).abs()).sum::<f32>();
    for step in 0..1200 {
        let (now, next) = (step as f32 * 0.02, (step + 1) as f32 * 0.02);
        for old in at(now).parcels {
            match at(next).parcels.iter().find(|p| p.command == old.command) {
                Some(new) => assert!(way(&old, new) < 0.25, "{old:?} jumps to {new:?}"),
                None => assert!(old.place[0] > HATCH - 0.01, "{old:?} is gone"),
            }
        }
    }
}

#[test]
fn the_hook_reads_before_it_decides() {
    let times = [RIDE / 2., RIDE + READ / 2., RIDE + READ + 0.5];
    let second = times.map(|t| at(ROUND + t));
    assert_eq!(second.each_ref().map(|p| p.now), [1, 1, 1]);
    assert_eq!(second.each_ref().map(|p| p.decided), [false, false, true]);
    assert_eq!(second.each_ref().map(|p| p.refused), [0, 0, 1]);
    assert_eq!(
        second.each_ref().map(|p| p.beam.is_some()),
        [false, true, false]
    );
    assert_eq!(second.each_ref().map(|p| p.arm > 0.1), [false, false, true]);
    assert_eq!(
        at(times[2]).arm,
        0.,
        "the arm does not push an allowed command"
    );
}
