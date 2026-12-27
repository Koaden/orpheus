use orpheus_domain::{Source, Track};

#[test]
fn identifies_a_track_after_its_first_source() {
    let source = Source::YouTube {
        video_id: "abc".into(),
    };

    let track = Track::new("Title", "Artist", None, source);

    assert_eq!("youtube:abc", track.id.to_string());
}
