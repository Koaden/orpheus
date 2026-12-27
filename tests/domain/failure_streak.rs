use orpheus_domain::{AfterFailure, FailureStreak};

#[test]
fn skips_a_track_that_cannot_be_played() {
    assert_eq!(AfterFailure::Skip, FailureStreak::default().record());
}

#[test]
fn stops_after_three_failures_in_a_row() {
    let mut streak = FailureStreak::default();
    streak.record();
    streak.record();

    assert_eq!(AfterFailure::Stop, streak.record());
}

#[test]
fn starts_counting_again_after_a_reset() {
    let mut streak = FailureStreak::default();
    streak.record();
    streak.record();

    streak.reset();

    assert_eq!(AfterFailure::Skip, streak.record());
}
