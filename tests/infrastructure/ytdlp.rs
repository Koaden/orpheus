use std::time::Duration;

use orpheus_domain::{CatalogError, Source, Track};
use orpheus_infrastructure::parse_tracks;
use serde_json::json;

#[test]
fn finds_nothing_when_youtube_has_no_mix() -> Result<(), CatalogError> {
    let tracks = parse_tracks(json!({}))?;

    assert!(tracks.is_empty());
    Ok(())
}

#[test]
fn reads_the_playable_entries_of_a_playlist() -> Result<(), CatalogError> {
    let answer = json!({"entries": [
        {"id": "abc", "title": "Song", "uploader": "Band", "duration": 61.0},
        {"id": "gone", "title": null}
    ]});

    let tracks = parse_tracks(answer)?;

    let source = Source::YouTube {
        video_id: "abc".into(),
    };
    let expected = Track::new("Song", "Band", Some(Duration::from_secs(61)), source);
    assert_eq!(vec![expected], tracks);
    Ok(())
}
