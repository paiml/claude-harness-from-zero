//! The three buttons, and a reader who wants less motion.

use harness_sim::clock::Clock;
use harness_sim::motion::{picture, RIDE, ROUND};

const REFUSED: [bool; 3] = [false, true, false];

/// Which command is at the gate, and has the hook decided?
fn seen(clock: &Clock) -> (usize, bool) {
    let picture = picture(&REFUSED, clock.time);
    (picture.now, picture.decided)
}

/// Does the picture stay the same until the next command starts?
fn rests(clock: &Clock) -> bool {
    let end = ((clock.time / ROUND) as usize + 1) as f32 * ROUND - 0.01;
    picture(&REFUSED, clock.time) == picture(&REFUSED, end)
}

#[test]
fn it_plays_to_the_end_and_rests() {
    let mut clock = Clock::new(3, false);
    let start = clock;
    assert_eq!((clock.time, seen(&clock)), (0., (0, false)));
    clock.go(ROUND + RIDE);
    assert_eq!(seen(&clock), (1, false));
    clock.play_or_pause();
    let paused = clock;
    clock.go(100.);
    assert_eq!(clock, paused);
    clock.again();
    assert_eq!(clock, start, "also after a pause");
    clock.go(1.);
    clock.play_or_pause();
    clock.play_or_pause();
    assert_eq!(clock.time, 1., "it goes on where it stopped");
    clock.go(100.);
    assert!(seen(&clock) == (2, true) && rests(&clock));
    clock.play_or_pause();
    assert_eq!(clock, start, "all is shown, so it begins again");
}

#[test]
fn next_shows_one_command_from_its_start_to_its_end() {
    let mut clock = Clock::new(3, false);
    for command in [1, 2, 0, 1] {
        clock.next();
        assert_eq!(clock.time, command as f32 * ROUND);
        assert_eq!(seen(&clock), (command, false));
        clock.go(100.);
        assert!(seen(&clock) == (command, true) && rests(&clock));
    }
}

#[test]
fn a_fast_finger_misses_no_command() {
    let mut clock = Clock::new(1000, false);
    for command in 1..1000 {
        clock.next();
        assert_eq!(picture(&[false; 1000], clock.time).now, command);
    }
}

#[test]
fn nothing_moves_by_itself_for_a_calm_reader() {
    let mut clock = Clock::new(3, true);
    for command in [0, 1, 2, 0] {
        assert!(seen(&clock) == (command, true) && rests(&clock));
        let before = clock;
        clock.go(100.);
        assert_eq!(clock, before);
        clock.next();
    }
    clock.play_or_pause();
    clock.go(100.);
    assert_eq!(seen(&clock), (2, true), "the reader asked for it");
}
