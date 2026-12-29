use std::time::Duration;

use orpheus_domain::{ResumePoint, Track};
use orpheus_tests::track;

fn three_minutes() -> Track {
    let mut track = track("a");
    track.duration = Some(Duration::from_secs(180));
    track
}

#[test]
fn resumes_in_the_middle_of_a_track() {
    let point = ResumePoint::new(three_minutes(), Duration::from_secs(90));

    assert_eq!(Duration::from_secs(90), point.position());
}

#[test]
fn starts_again_a_track_left_as_it_was_ending() {
    let point = ResumePoint::new(three_minutes(), Duration::from_secs(175));

    assert_eq!(Duration::ZERO, point.position());
}
