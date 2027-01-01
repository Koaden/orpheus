use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Duration;

use orpheus_domain::{
    CatalogError, Credit, Discography, DownloadError, LyricsError, LyricsSource, ResolveError,
    Source, StreamNeed, StreamResolver, SyncedLyrics, Track, TrackCatalog, TrackFiles,
};
use orpheus_infrastructure::{
    LrclibLyricsSource, YouTubeLyricsSource, YtDlp, YtDlpBridge, parse_album, parse_search,
    parse_tracks,
};
use orpheus_tests::{album_id, artist_id, track};
use serde_json::{Value, json};

struct FixedBridge {
    answer: Result<Value, String>,
    asked: RefCell<Vec<Value>>,
}

impl FixedBridge {
    fn answering(answer: Result<Value, String>) -> Self {
        Self {
            answer,
            asked: RefCell::default(),
        }
    }
}

impl YtDlpBridge for &FixedBridge {
    fn ask(&self, request: &Value) -> Result<Value, String> {
        self.asked.borrow_mut().push(request.clone());
        self.answer.clone()
    }
}

#[test]
fn a_file_already_gone_weighs_nothing() -> Result<(), DownloadError> {
    let bridge = FixedBridge::answering(Ok(json!({})));
    let folder = YtDlp::with_bridge(&bridge).downloading_into(PathBuf::from("nowhere"));

    assert_eq!(0, folder.size(Path::new("nowhere/gone.webm"))?);
    Ok(())
}

#[test]
fn asks_the_bridge_for_a_reliable_stream() -> Result<(), ResolveError> {
    let bridge = FixedBridge::answering(Ok(json!({"url": "https://stream"})));

    let url = YtDlp::with_bridge(&bridge).resolve(&track("abc"), StreamNeed::Reliable)?;

    assert_eq!("https://stream", url.0);
    let expected = json!({"op": "resolve", "video_id": "abc", "reliable": true});
    assert_eq!(vec![expected], *bridge.asked.borrow());
    Ok(())
}

#[test]
fn refuses_an_answer_without_a_stream() {
    let bridge = FixedBridge::answering(Ok(json!({})));

    let resolved = YtDlp::with_bridge(&bridge).resolve(&track("abc"), StreamNeed::Fast);

    assert!(resolved.is_err());
}

#[test]
fn reports_what_went_wrong_in_the_bridge() {
    let bridge = FixedBridge::answering(Err("no network".into()));

    let resolved = YtDlp::with_bridge(&bridge).resolve(&track("abc"), StreamNeed::Fast);

    assert!(resolved.is_err_and(|error| error.to_string().contains("no network")));
}

#[test]
fn finds_nothing_when_youtube_has_no_mix() -> Result<(), CatalogError> {
    let tracks = parse_tracks(json!({}))?;

    assert!(tracks.is_empty());
    Ok(())
}

#[test]
fn asks_the_radio_of_an_album() -> Result<(), CatalogError> {
    let bridge = FixedBridge::answering(Ok(json!({})));

    YtDlp::with_bridge(&bridge).album_radio(&album_id("discovery"))?;

    let expected = json!({"op": "album_radio", "album_id": "discovery", "limit": 50});
    assert_eq!(vec![expected], *bridge.asked.borrow());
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
    let expected = Track::new("Song", "Band", Some(Duration::from_secs(61)), source)
        .with_cover("https://i.ytimg.com/vi/abc/mqdefault.jpg");
    assert_eq!(vec![expected], tracks);
    Ok(())
}

#[test]
fn prefers_the_art_found_by_the_catalog_to_the_frame_of_the_video() -> Result<(), CatalogError> {
    let answer = json!({"entries": [{"id": "abc", "title": "Song", "cover": "https://art"}]});

    let tracks = parse_tracks(answer)?;

    assert_eq!(Some("https://art"), tracks[0].cover.as_deref());
    Ok(())
}

#[test]
fn tells_which_artist_and_album_a_found_track_comes_from() -> Result<(), CatalogError> {
    let answer = json!({"entries": [
        {"id": "abc", "title": "Song", "artist_id": "artist", "album": "album"}
    ]});

    let found = parse_search(answer)?;

    assert_eq!(Some(artist_id("artist")), found.tracks[0].artist_id);
    assert_eq!(Some(album_id("album")), found.tracks[0].album);
    Ok(())
}

#[test]
fn asks_whether_a_channel_has_the_page_of_an_artist() -> Result<(), CatalogError> {
    let bridge = FixedBridge::answering(Ok(json!({"found": false})));

    let found = YtDlp::with_bridge(&bridge).has_artist_page(&artist_id("channel"))?;

    assert!(!found);
    let expected = json!({"op": "artist_page", "artist_id": "channel"});
    assert_eq!(vec![expected], *bridge.asked.borrow());
    Ok(())
}

#[test]
fn reads_an_album_under_the_identifier_it_was_asked_with() -> Result<(), CatalogError> {
    let answer = json!({
        "title": "Moments", "artist": "Band", "artist_id": "artist", "kind": "Album",
        "year": "2019", "entries": [{"id": "abc", "title": "Song"}]
    });

    let page = parse_album(&album_id("album"), answer)?;

    assert_eq!("album", page.album.id.to_string());
    assert_eq!(Some(artist_id("artist")), page.artist_id);
    assert_eq!(1, page.tracks.len());
    Ok(())
}

#[test]
fn asks_lrclib_by_the_first_of_those_who_made_the_track() -> Result<(), LyricsError> {
    let bridge = FixedBridge::answering(Ok(json!({"matches": []})));
    let mut duet = track("abc").with_credits(vec![Credit {
        name: "Mika".into(),
        artist_id: None,
    }]);
    duet.duration = Some(Duration::from_secs(200));

    LrclibLyricsSource::new(&bridge).candidates(&duet)?;

    let asked = &bridge.asked.borrow()[0];
    assert_eq!("lyrics", asked["op"]);
    assert_eq!("abc", asked["songs"][0]["title"]);
    assert_eq!("Mika", asked["songs"][0]["artist"]);
    assert_eq!(200, asked["seconds"]);
    Ok(())
}

#[test]
fn reads_the_songs_lrclib_matched() -> Result<(), LyricsError> {
    let matched = json!({
        "duration": 200.0,
        "syncedLyrics": "[00:01.00] one",
        "plainLyrics": null,
        "instrumental": false,
    });
    let bridge = FixedBridge::answering(Ok(json!({"matches": [matched]})));

    let candidates = LrclibLyricsSource::new(&bridge).candidates(&track("abc"))?;

    assert_eq!(Some(Duration::from_secs(200)), candidates[0].duration);
    assert_eq!(SyncedLyrics::parse("[00:01.00] one"), candidates[0].synced);
    assert_eq!(None, candidates[0].plain);
    Ok(())
}

#[test]
fn reads_the_lyrics_youtube_music_shows_for_the_video() -> Result<(), LyricsError> {
    let answer = json!({"synced": [[1000, "one"]], "plain": "one"});
    let bridge = FixedBridge::answering(Ok(answer));

    let candidates = YouTubeLyricsSource::new(&bridge).candidates(&track("abc"))?;

    assert_eq!(SyncedLyrics::parse("[00:01.00] one"), candidates[0].synced);
    let expected = json!({"op": "video_lyrics", "video_id": "abc"});
    assert_eq!(vec![expected], *bridge.asked.borrow());
    Ok(())
}

#[test]
fn has_no_candidate_for_a_video_without_lyrics() -> Result<(), LyricsError> {
    let bridge = FixedBridge::answering(Ok(json!({"synced": null, "plain": null})));

    let candidates = YouTubeLyricsSource::new(&bridge).candidates(&track("abc"))?;

    assert!(candidates.is_empty());
    Ok(())
}
