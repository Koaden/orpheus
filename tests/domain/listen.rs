use std::time::Duration;

use orpheus_domain::Listen;
use orpheus_tests::track;

fn heard(positions: &[u64]) -> Duration {
    let mut listen = Listen::new(track("a"));
    for position in positions {
        listen.heard_at(Duration::from_secs(*position));
    }
    listen.listened
}

#[test]
fn counts_the_time_the_player_moved_through() {
    assert_eq!(Duration::from_secs(3), heard(&[1, 2, 3]));
}

#[test]
fn counts_nothing_while_paused() {
    assert_eq!(Duration::from_secs(2), heard(&[2, 2, 2]));
}

#[test]
fn leaves_out_what_was_jumped_over_or_back() {
    assert_eq!(Duration::from_secs(4), heard(&[2, 100, 101, 10, 11]));
}
