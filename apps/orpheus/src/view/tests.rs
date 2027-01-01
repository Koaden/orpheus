//! The names and shapes the page reads. It has no types to check them against.

use std::time::Duration;

use orpheus_application::{Around, ListedPlaylist, Origin, RecentCollection};
use orpheus_domain::{
    Album, AlbumPage, Artist, DeviceId, DeviceKind, Elsewhere, LyricLine, Lyrics, MixOffer,
    MixSubject, PairedDevice, PlainLyrics, Playback, Playlist, PlaylistArt, PlaylistId,
    PlaylistName, QueueSnapshot, SearchPick, Source, SyncKey, SyncedLyrics, Track,
};
use orpheus_tests::{album_id, artist_id, track};
use serde::Serialize;
use serde_json::{Value, json};

use super::{
    AlbumPageView, AroundView, DeviceView, LyricsView, MixPageView, MixView, OfferView, OriginView,
    PickView, PlaylistView, RecentView, TrackView,
};

fn sent(view: impl Serialize) -> Value {
    serde_json::to_value(view).expect("a view is JSON")
}

fn song(video_id: &str, seconds: Option<u64>) -> Track {
    let source = Source::YouTube {
        video_id: video_id.into(),
    };
    Track::new("Title", "Artist", seconds.map(Duration::from_secs), source)
}

#[test]
fn a_track() {
    let track = song("a", Some(90))
        .with_cover("cover.jpg")
        .with_artist(artist_id("artist-1"))
        .with_album(album_id("album-1"));

    let expected = json!({
        "id": "youtube:a",
        "title": "Title",
        "artist": "Artist",
        "seconds": 90,
        "cover": "cover.jpg",
        "artist_id": "artist-1",
        "credits": [],
        "album": "album-1",
    });
    assert_eq!(expected, sent(TrackView::from(&track)));
}

#[test]
fn a_playlist() {
    let listed = ListedPlaylist {
        playlist: Playlist {
            id: PlaylistId::liked(),
            name: None,
            size: 1,
            art: PlaylistArt::Cover("cover.jpg".into()),
            mix: None,
            shuffled: true,
        },
        holds: true,
        downloaded: false,
    };

    let expected = json!({
        "id": "liked",
        "liked": true,
        "name": null,
        "size": 1,
        "art": ["cover.jpg"],
        "pictured": false,
        "mix": null,
        "shuffle": true,
        "holds": true,
        "downloaded": false,
    });
    assert_eq!(expected, sent(PlaylistView::from(listed)));
}

#[test]
fn an_album_page_lasts_as_long_as_its_tracks() {
    let page = AlbumPage {
        album: Album {
            id: album_id("album-1"),
            title: "Record".into(),
            artist: "Artist".into(),
            kind: "EP".into(),
            year: None,
            cover: None,
        },
        artist_id: None,
        tracks: vec![song("a", Some(60)), song("b", Some(30))],
    };

    let sent = sent(AlbumPageView::from(&page));

    assert_eq!(json!(90), sent["seconds"]);
    let album = json!({
        "id": "album-1",
        "title": "Record",
        "artist": "Artist",
        "kind": "EP",
        "year": null,
        "cover": null,
    });
    assert_eq!(album, sent["album"]);
}

#[test]
fn where_the_queue_comes_from() {
    let playlist = Origin::Playlist {
        id: PlaylistId::liked(),
        name: PlaylistName::new("Evening").ok(),
    };

    assert_eq!(
        json!({ "kind": "playlist", "name": "Evening" }),
        sent(OriginView::from(&playlist))
    );
    assert_eq!(
        json!({ "kind": "downloads" }),
        sent(OriginView::from(&Origin::Downloads))
    );
}

#[test]
fn lyrics_of_each_kind() {
    let line = LyricLine {
        at: Duration::from_millis(1500),
        text: "words".into(),
    };
    let synced = SyncedLyrics::new(vec![line]).map(Lyrics::Synced);
    let plain = PlainLyrics::new("words").map(Lyrics::Plain);

    assert_eq!(
        json!({ "kind": "synced", "lines": [{ "milliseconds": 1500, "text": "words" }] }),
        sent(LyricsView::from(synced.as_ref()))
    );
    assert_eq!(
        json!({ "kind": "plain", "text": "words" }),
        sent(LyricsView::from(plain.as_ref()))
    );
    assert_eq!(
        json!({ "kind": "instrumental" }),
        sent(LyricsView::from(Some(&Lyrics::Instrumental)))
    );
    assert_eq!(json!({ "kind": "none" }), sent(LyricsView::from(None)));
}

#[test]
fn what_was_played_is_named_after_its_kind() {
    let album = Album {
        id: album_id("album-1"),
        title: "Record".into(),
        artist: "Artist".into(),
        kind: "Album".into(),
        year: None,
        cover: None,
    };

    let expected = json!({ "album": {
        "id": "album-1",
        "title": "Record",
        "artist": "Artist",
        "kind": "Album",
        "year": null,
        "cover": null,
    }});
    assert_eq!(
        expected,
        sent(RecentView::from(RecentCollection::Album(album)))
    );
}

#[test]
fn what_was_picked_is_named_after_its_kind() {
    let artist = Artist {
        id: artist_id("artist-1"),
        name: "Artist".into(),
        cover: None,
    };
    let album = Album {
        id: album_id("album-1"),
        title: "Record".into(),
        artist: "Artist".into(),
        kind: "Album".into(),
        year: None,
        cover: None,
    };
    let track = song("a", None);

    assert_eq!(
        json!({ "track": sent(TrackView::from(&track)) }),
        sent(PickView::from(&SearchPick::Track(track)))
    );
    assert_eq!(
        json!({ "artist": { "id": "artist-1", "name": "Artist", "cover": null } }),
        sent(PickView::from(&SearchPick::Artist(artist)))
    );
    assert_eq!(
        "Record",
        sent(PickView::from(&SearchPick::Album(album)))["album"]["title"]
    );
}

#[test]
fn a_playlist_played_lately_is_named_after_its_kind() {
    let listed = ListedPlaylist {
        playlist: Playlist {
            id: PlaylistId::liked(),
            name: None,
            size: 0,
            art: PlaylistArt::of(None, []),
            mix: None,
            shuffled: false,
        },
        holds: false,
        downloaded: false,
    };

    let view = sent(RecentView::from(RecentCollection::Playlist(listed)));

    assert_eq!(true, view["playlist"]["liked"]);
}

#[test]
fn a_mix_offered() {
    let offer = MixOffer {
        subject: MixSubject::Genre("Rock".into()),
        cover: Some("cover.jpg".into()),
    };

    assert_eq!(
        json!({ "id": "genre:Rock", "name": "Rock", "cover": "cover.jpg" }),
        sent(MixView::from(&offer))
    );
    assert_eq!(
        json!({ "kind": "mix", "name": "Air" }),
        sent(OriginView::from(&Origin::Mix("Air".into())))
    );
}

#[test]
fn a_mix_page() {
    let page = sent(MixPageView::new(
        &MixSubject::Artist("Air".into()),
        Some("cover.jpg".into()),
        &[],
    ));

    assert_eq!(
        json!({
            "id": "Air", "name": "Air", "cover": "cover.jpg", "seconds": 0, "tracks": []
        }),
        page
    );
}

#[test]
fn a_paired_device_keeps_its_key_to_itself() {
    let device = PairedDevice {
        id: DeviceId::new("pixel"),
        kind: DeviceKind::Phone,
        key: SyncKey([7; 32]),
        synced: Some(1_000),
    };

    assert_eq!(
        json!({ "id": "pixel", "kind": "phone", "synced": 1000 }),
        sent(DeviceView::from(&device))
    );
}

#[test]
fn a_device_listened_on_elsewhere() {
    let offer = OfferView::from(&Elsewhere {
        device: DeviceId::new("pixel"),
        kind: DeviceKind::Phone,
        playback: Playback {
            queue: QueueSnapshot::of(track("a")),
            position: Duration::from_millis(61_500),
            playing: true,
        },
    });

    assert_eq!(
        json!({ "id": "pixel", "kind": "phone", "title": "a", "position": 61 }),
        sent(offer)
    );
}

#[test]
fn a_device_around() {
    let around = Around {
        device: DeviceId::new("pixel"),
        kind: DeviceKind::Phone,
        reached: true,
        playing: false,
    };

    assert_eq!(
        json!({ "id": "pixel", "kind": "phone", "reached": true, "playing": false }),
        sent(AroundView::from(&around))
    );
}
