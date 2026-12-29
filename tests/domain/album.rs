use std::time::Duration;

use orpheus_domain::{Album, AlbumPage, Track};
use orpheus_tests::{album_id, track};

fn page(tracks: Vec<Track>) -> AlbumPage {
    let album = Album {
        id: album_id("album"),
        title: "Moments".into(),
        artist: "Hollow Coves".into(),
        kind: "Album".into(),
        year: None,
        cover: None,
    };
    AlbumPage {
        album,
        artist_id: None,
        tracks,
    }
}

fn lasting(seconds: u64) -> Track {
    let mut track = track("a");
    track.duration = Some(Duration::from_secs(seconds));
    track
}

#[test]
fn lasts_as_long_as_its_tracks() {
    let album = page(vec![lasting(60), lasting(30)]);

    assert_eq!(Some(Duration::from_secs(90)), album.duration());
}

#[test]
fn has_no_length_when_a_track_does_not_tell_its_own() {
    let album = page(vec![lasting(60), track("b")]);

    assert_eq!(None, album.duration());
}
