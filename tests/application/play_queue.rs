use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use orpheus_application::{PlayQueueError, SessionError};
use orpheus_domain::{
    AlbumId, AlbumPage, ArtistId, ArtistPage, CatalogError, Discography, Repeat, SearchResults,
    Track, TrackCatalog,
};
use orpheus_tests::track;

use crate::fakes::{MemoryLibrary, RecordingPlayer, UrlFromId, open_session, searched, with_radio};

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
