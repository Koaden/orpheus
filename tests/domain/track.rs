use std::time::Duration;

use orpheus_domain::{Source, Track, TrackId};
use orpheus_tests::track;

#[test]
fn identifies_a_track_after_its_first_source() {
    let source = Source::YouTube {
        video_id: "abc".into(),
    };

    let track = Track::new("Title", "Artist", None, source);

    assert_eq!("youtube:abc", track.id().to_string());
}

#[test]
fn reaches_no_further_than_its_end() {
    let mut short = track("a");
    short.duration = Some(Duration::from_secs(30));

    let reached = short.reachable_position(Duration::from_secs(90));

    assert_eq!(Duration::from_secs(30), reached);
}

#[test]
fn reaches_any_position_when_its_length_is_unknown() {
    let mut endless = track("a");
    endless.duration = None;

    let reached = endless.reachable_position(Duration::from_secs(90));

    assert_eq!(Duration::from_secs(90), reached);
}

#[test]
fn reads_back_its_identifier() {
    let id = track("abc").id().clone();

    assert_eq!(Some(id), TrackId::parse("youtube:abc"));
}

#[test]
fn takes_no_text_without_a_source_and_its_video_for_an_identifier() {
    for text in ["", "abc", "youtube:", "youtube:  ", "vimeo:abc"] {
        assert_eq!(None, TrackId::parse(text), "{text}");
    }
}
