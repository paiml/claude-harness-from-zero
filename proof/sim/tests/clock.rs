//! The three buttons, and a reader who wants less motion.

use harness_sim::clock::Clock;
use harness_sim::motion::{picture, RIDE, ROUND};

const REFUSED: [bool; 3] = [false, true, false];

/// Which command is at the gate, and has the hook decided?
fn seen(clock: &Clock) -> (usize, bool) {
    let picture = picture(&REFUSED, clock.time);
    (picture.now, picture.decided)
}

#[test]
fn it_plays_to_the_end_and_rests() {
    let mut clock = Clock::new(3, false);
    assert_eq!(seen(&clock), (0, false));
    clock.go(ROUND + RIDE);
    assert_eq!(seen(&clock), (1, false));
    clock.play_or_pause();
    let paused = clock;
    clock.go(100.);
    assert_eq!(clock, paused);
    clock.play_or_pause();
    clock.go(100.);
    assert_eq!(seen(&clock), (2, true));
    clock.play_or_pause();
    assert_eq!(
        clock,
        Clock::new(3, false),
        "all is shown, so it begins again"
    );
    clock.go(9.);
    clock.again();
    assert_eq!(clock, Clock::new(3, false));
}

#[test]
fn next_shows_one_command_and_rests() {
    for calm in [false, true] {
        let mut clock = Clock::new(3, calm);
        for command in [1, 2, 0, 1] {
            clock.next();
            assert_eq!(seen(&clock), (command, calm), "it starts before the gate");
            clock.go(100.);
            assert_eq!(seen(&clock), (command, true));
        }
    }
}

#[test]
fn nothing_moves_by_itself_for_a_calm_reader() {
    let mut clock = Clock::new(3, true);
    assert_eq!(seen(&clock), (0, true));
    let before = clock;
    clock.go(100.);
    assert_eq!(clock, before);
    clock.play_or_pause();
    clock.go(100.);
    assert_eq!(seen(&clock), (2, true));
}
