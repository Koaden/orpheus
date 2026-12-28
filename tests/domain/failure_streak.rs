use orpheus_domain::{AfterFailure, FailureStreak};

#[test]
fn retries_a_refused_track_once() {
    let mut streak = FailureStreak::default();

    assert_eq!(AfterFailure::Retry, streak.refused());
    assert_eq!(AfterFailure::Skip, streak.refused());
}

#[test]
fn gives_the_next_track_its_own_retry() {
    let mut streak = FailureStreak::default();
    streak.refused();

    streak.next_track();

    assert_eq!(AfterFailure::Retry, streak.refused());
}

#[test]
fn skips_a_track_that_cannot_be_played() {
    let mut streak = FailureStreak::default();

    assert_eq!(AfterFailure::Skip, streak.give_up());
    assert!(streak.is_skipping());
}

#[test]
fn no_longer_skips_once_cancelled() {
    let mut streak = FailureStreak::default();
    streak.give_up();

    streak.cancel_skip();

    assert!(!streak.is_skipping());
}

#[test]
fn no_longer_skips_on_the_next_track() {
    let mut streak = FailureStreak::default();
    streak.give_up();

    streak.next_track();

    assert!(!streak.is_skipping());
}

#[test]
fn stops_after_three_failures_in_a_row() {
    let mut streak = FailureStreak::default();
    streak.give_up();
    streak.give_up();

    assert_eq!(AfterFailure::Stop, streak.give_up());
    assert!(!streak.is_skipping());
}

#[test]
fn starts_counting_again_after_a_reset() {
    let mut streak = FailureStreak::default();
    streak.give_up();
    streak.give_up();

    streak.reset();

    assert_eq!(AfterFailure::Skip, streak.give_up());
}
