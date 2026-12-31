use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use orpheus_application::{PlayQueueError, Session, SessionError};
use orpheus_domain::{
    AlbumId, AlbumPage, ArtistId, ArtistPage, CatalogError, Discography, DownloadLibrary,
    GenreGuide, GenrePlaylist, Listen, ListeningHistory, PlaylistId, PlaylistLibrary, Repeat,
    SearchResults, Track, TrackCatalog,
};
use orpheus_tests::{album_id, track};

use crate::fakes::{
    Fakes, FixedCatalog, MemoryLibrary, RecordingPlayer, UrlFromId, open_session, searched,
    with_radio,
};

#[test]
fn chains_the_radio_after_a_single_track() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = with_radio(vec![track("a")], vec![track("a"), track("b")], &player)?;
    session.play(0)?;

    *player.finished.borrow_mut() = true;
    let advanced = session.advance_if_finished()?;

    assert!(advanced);
    assert_eq!(vec!["youtube:a", "youtube:b"], *player.played.borrow());
    Ok(())
}

#[test]
fn does_not_stop_the_player_between_two_tracks() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(vec![track("a"), track("b")], &player)?;
    session.play_from(0)?;

    *player.finished.borrow_mut() = true;
    session.advance_if_finished()?;

    assert!(!*player.stopped.borrow());
    Ok(())
}

#[test]
fn stops_the_player_once_the_queue_is_over() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(vec![track("a")], &player)?;
    session.play(0)?;

    *player.finished.borrow_mut() = true;
    session.advance_if_finished()?;

    assert!(*player.stopped.borrow());
    Ok(())
}

#[test]
fn keeps_playing_the_current_track_until_it_ends() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(vec![track("a"), track("b")], &player)?;
    session.play_from(0)?;

    assert!(!session.advance_if_finished()?);
    assert_eq!(vec!["youtube:a"], *player.played.borrow());
    Ok(())
}

#[test]
fn skips_a_track_that_cannot_be_played() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let found = vec![track("a"), track("broken"), track("c")];
    let mut session = searched(found, &player)?;
    session.play_from(0)?;

    *player.finished.borrow_mut() = true;
    let failure = session.advance_if_finished();
    *player.idle.borrow_mut() = true;
    let advanced = session.advance_if_finished()?;

    assert!(failure.is_err());
    assert!(advanced);
    assert_eq!(vec!["youtube:a", "youtube:c"], *player.played.borrow());
    Ok(())
}

#[test]
fn stops_skipping_after_three_failures_in_a_row() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(vec![track("broken"); 5], &player)?;

    assert!(session.play_from(0).is_err());
    *player.idle.borrow_mut() = true;
    assert!(session.advance_if_finished().is_err());
    assert!(session.advance_if_finished().is_err());

    assert!(matches!(session.advance_if_finished(), Ok(false)));
    Ok(())
}

#[test]
fn says_when_there_is_no_next_track() -> Result<(), SessionError> {
    let mut session = searched(vec![track("a")], &RecordingPlayer::default())?;
    session.play(0)?;

    assert!(!session.play_next()?);
    Ok(())
}

#[test]
fn waits_for_the_radio_when_skipping_the_last_track() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = with_radio(vec![track("a")], vec![track("b")], &player)?;
    session.play(0)?;

    assert!(session.play_next()?);
    assert_eq!(vec!["youtube:a", "youtube:b"], *player.played.borrow());
    Ok(())
}

#[test]
fn drops_the_pending_radio_of_a_replaced_queue() -> Result<(), SessionError> {
    let found = vec![track("a"), track("b")];
    let mut session = with_radio(found, vec![track("radio")], &RecordingPlayer::default())?;
    session.play(0)?;

    session.play_from(0)?;
    session.advance_if_finished()?;

    assert_eq!(2, session.queue().tracks().count());
    Ok(())
}

#[test]
fn drops_the_pending_radio_when_it_is_no_longer_wanted() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = with_radio(vec![track("a")], vec![track("radio")], &player)?;
    session.play(0)?;

    session.set_repeat(Repeat::One);

    assert!(!session.play_next()?);
    assert_eq!(1, session.queue().tracks().count());
    Ok(())
}

/// Its radio fails the first time only.
#[derive(Clone, Default)]
struct FlakyRadio {
    failed: Arc<AtomicBool>,
}

impl TrackCatalog for FlakyRadio {
    fn search(&self, _query: &str) -> Result<SearchResults, CatalogError> {
        Ok(SearchResults {
            tracks: vec![track("a")],
            ..SearchResults::default()
        })
    }

    fn radio(&self, _seed: &Track) -> Result<Vec<Track>, CatalogError> {
        if self.failed.swap(true, Ordering::SeqCst) {
            return Ok(vec![track("b")]);
        }
        Err(CatalogError::Unavailable("offline".into()))
    }

    fn album_radio(&self, _album: &AlbumId) -> Result<Vec<Track>, CatalogError> {
        Err(CatalogError::Unavailable("offline".into()))
    }
}

impl GenreGuide for FlakyRadio {
    fn genre_playlists(&self, _artists: &[String]) -> Result<Vec<GenrePlaylist>, CatalogError> {
        Err(CatalogError::Unavailable("offline".into()))
    }

    fn genre_tracks(&self, _playlist: &str) -> Result<Vec<Track>, CatalogError> {
        Err(CatalogError::Unavailable("offline".into()))
    }
}

impl Discography for FlakyRadio {
    fn artist(&self, _id: &ArtistId) -> Result<ArtistPage, CatalogError> {
        Err(CatalogError::Unavailable("offline".into()))
    }

    fn has_artist_page(&self, _id: &ArtistId) -> Result<bool, CatalogError> {
        Err(CatalogError::Unavailable("offline".into()))
    }

    fn album(&self, _id: &AlbumId) -> Result<AlbumPage, CatalogError> {
        Err(CatalogError::Unavailable("offline".into()))
    }
}

#[test]
fn reports_a_radio_that_cannot_be_loaded_and_asks_for_it_again() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let catalog = FlakyRadio::default();
    let mut session = open_session(catalog, UrlFromId, &player, MemoryLibrary::default());
    session.search("query").map_err(PlayQueueError::from)?;
    session.play(0)?;

    assert!(matches!(
        session.play_next(),
        Err(PlayQueueError::Catalog(_))
    ));
    assert!(session.play_next()?);
    assert_eq!(vec!["youtube:a", "youtube:b"], *player.played.borrow());
    Ok(())
}

fn asked(catalog: &FixedCatalog) -> Vec<String> {
    let mut asked = catalog.asked.lock().expect("no test panics here").clone();
    asked.sort();
    asked
}

/// A session on these results, played as a list, once its radio has arrived.
fn playing_list(
    catalog: FixedCatalog,
    library: MemoryLibrary,
) -> Result<Session<Fakes<FixedCatalog>>, SessionError> {
    let player = RecordingPlayer::default();
    let mut session = open_session(catalog, UrlFromId, &player, library);
    session.search("query").map_err(PlayQueueError::from)?;
    session.play_from(0)?;
    let listed = session.queue().tracks().count();
    for _ in 0..500 {
        session.advance_if_finished()?;
        if session.queue().tracks().count() > listed {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    Ok(session)
}

fn queued(session: &Session<Fakes<FixedCatalog>>) -> Vec<String> {
    let tracks = session.queue().tracks();
    tracks.map(|track| track.title.clone()).collect()
}

#[test]
fn adds_the_radios_of_several_tracks_before_the_queue_ends() -> Result<(), SessionError> {
    let catalog = FixedCatalog {
        found: vec![track("a"), track("b"), track("c")],
        radios: vec![
            ("a", vec![track("from-a")]),
            ("b", vec![track("from-b")]),
            ("c", vec![track("from-c")]),
        ],
        ..FixedCatalog::default()
    };

    let session = playing_list(catalog.clone(), MemoryLibrary::default())?;

    assert_eq!(vec!["a", "b", "c"], asked(&catalog));
    assert_eq!(
        vec!["a", "b", "c", "from-c", "from-a", "from-b"],
        queued(&session)
    );
    Ok(())
}

#[test]
fn keeps_the_radios_that_answer_when_one_fails() -> Result<(), SessionError> {
    let catalog = FixedCatalog {
        found: vec![track("a"), track("b")],
        radio: vec![track("radio")],
        failing: vec!["a"],
        ..FixedCatalog::default()
    };

    let session = playing_list(catalog, MemoryLibrary::default())?;

    assert_eq!(vec!["a", "b", "radio"], queued(&session));
    Ok(())
}

fn of_album(id: &str) -> Track {
    track(id).with_album(album_id("discovery"))
}

#[test]
fn asks_the_radio_of_the_album_that_is_heard() -> Result<(), SessionError> {
    let catalog = FixedCatalog {
        found: vec![of_album("a"), of_album("b")],
        album_radio: vec![track("a"), track("close")],
        ..FixedCatalog::default()
    };

    let session = playing_list(catalog.clone(), MemoryLibrary::default())?;

    assert_eq!(vec!["album:discovery"], asked(&catalog));
    assert_eq!(vec!["a", "b", "close"], queued(&session));
    Ok(())
}

#[test]
fn falls_back_to_the_tracks_when_the_album_has_nothing_new() -> Result<(), SessionError> {
    let catalog = FixedCatalog {
        found: vec![of_album("a"), of_album("b")],
        album_radio: vec![track("a")],
        radio: vec![track("radio")],
        ..FixedCatalog::default()
    };

    let session = playing_list(catalog, MemoryLibrary::default())?;

    assert_eq!(vec!["a", "b", "radio"], queued(&session));
    Ok(())
}

#[test]
fn leaves_out_of_the_radio_what_is_skipped_and_favours_what_is_liked() -> Result<(), SessionError> {
    let mut library = MemoryLibrary::default();
    for _ in 0..2 {
        let mut skipped = Listen::new(track("skipped"));
        skipped.heard_at(Duration::from_secs(3));
        library.record(&skipped).expect("a fake records");
    }
    library.add_to_playlist(&PlaylistId::liked(), &track("liked"))?;
    let catalog = FixedCatalog {
        found: vec![track("a")],
        radio: vec![track("skipped"), track("plain"), track("liked")],
        ..FixedCatalog::default()
    };

    let session = playing_list(catalog, library)?;

    assert_eq!(vec!["a", "liked", "plain"], queued(&session));
    Ok(())
}

#[test]
fn goes_on_with_the_downloads_offline() -> Result<(), SessionError> {
    let mut library = MemoryLibrary::default();
    for id in ["a", "kept"] {
        library.keep_download(&track(id), Path::new(id))?;
    }
    let catalog = FixedCatalog {
        found: vec![track("a")],
        ..FixedCatalog::default()
    };
    let player = RecordingPlayer::default();
    let mut session = open_session(catalog.clone(), UrlFromId, &player, library);
    session.search("query").map_err(PlayQueueError::from)?;
    session.set_online(false)?;
    session.play(0)?;

    assert!(session.play_next()?);
    assert_eq!(vec!["youtube:a", "youtube:kept"], *player.played.borrow());
    assert!(asked(&catalog).is_empty());
    Ok(())
}

#[test]
fn does_not_bring_back_a_track_taken_out_of_the_queue() -> Result<(), SessionError> {
    let mut library = MemoryLibrary::default();
    for id in ["a", "b", "c"] {
        library.keep_download(&track(id), Path::new(id))?;
    }
    let catalog = FixedCatalog {
        found: vec![track("a"), track("b"), track("c")],
        ..FixedCatalog::default()
    };
    let player = RecordingPlayer::default();
    let mut session = open_session(catalog, UrlFromId, &player, library);
    session.search("query").map_err(PlayQueueError::from)?;
    session.set_online(false)?;
    session.play_from(0)?;

    session.remove_from_queue(2)?;
    session.advance_if_finished()?;

    assert_eq!(vec!["a", "b"], queued(&session));
    Ok(())
}
