use std::time::Duration;

use orpheus_domain::{Source, Track};
use orpheus_tests::track;

#[test]
fn identifies_a_track_after_its_first_source() {
    let source = Source::YouTube {
        video_id: "abc".into(),
    };

    let track = Track::new("Title", "Artist", None, source);

    assert_eq!("youtube:abc", track.id.to_string());
}

#[test]
fn reaches_no_further_than_its_end() {
    let short = Track {
        duration: Some(Duration::from_secs(30)),
        ..track("a")
    };

    let reached = short.reachable_position(Duration::from_secs(90));

    assert_eq!(Duration::from_secs(30), reached);
}

#[test]
fn reaches_any_position_when_its_length_is_unknown() {
    let endless = Track {
        duration: None,
        ..track("a")
    };

    let reached = endless.reachable_position(Duration::from_secs(90));

    assert_eq!(Duration::from_secs(90), reached);
}
