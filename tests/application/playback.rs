use std::time::Duration;

use orpheus_application::{Playback, PlaybackError};
use orpheus_domain::{CatalogError, EndOfQueue, Track, TrackCatalog, Volume};
use orpheus_tests::{AlwaysFirst, track};

use crate::fakes::{FixedRadio, RecordingPlayer, UrlFromId};

#[test]
fn chains_the_radio_after_a_single_track() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let radio = FixedRadio(vec![track("a"), track("b")]);
    let mut playback = Playback::new(radio, UrlFromId, player.clone(), AlwaysFirst);
    playback.play(vec![track("a")], 0)?;
    playback.prepare_next();

    *player.finished.borrow_mut() = true;
    let advanced = playback.advance_if_finished()?;

    assert!(advanced);
    assert_eq!(vec!["youtube:a", "youtube:b"], *player.played.borrow());
    Ok(())
}

#[test]
fn tells_the_player_which_track_it_plays() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);

    playback.play(vec![track("a"), track("b")], 1)?;

    assert_eq!(vec!["b"], *player.shown.borrow());
    Ok(())
}

#[test]
fn does_not_stop_the_player_between_two_tracks() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);
    playback.play(vec![track("a"), track("b")], 0)?;

    *player.finished.borrow_mut() = true;
    playback.advance_if_finished()?;

    assert!(!*player.stopped.borrow());
    Ok(())
}

#[test]
fn stops_the_player_once_the_queue_is_over() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);
    playback.set_end_of_queue(EndOfQueue::Stop);
    playback.play(vec![track("a")], 0)?;

    *player.finished.borrow_mut() = true;
    playback.advance_if_finished()?;

    assert!(*player.stopped.borrow());
    Ok(())
}

#[test]
fn keeps_playing_the_current_track_until_it_ends() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);
    playback.play(vec![track("a"), track("b")], 0)?;

    assert!(!playback.advance_if_finished()?);
    assert_eq!(vec!["youtube:a"], *player.played.borrow());
    Ok(())
}

#[test]
fn retries_a_refused_track_once_with_a_reliable_stream() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);
    playback.play(vec![track("a")], 0)?;

    *player.failed.borrow_mut() = true;
    playback.advance_if_finished()?;
    *player.failed.borrow_mut() = true;
    let second_failure = playback.advance_if_finished();

    assert!(second_failure.is_err());
    assert_eq!(
        vec!["youtube:a", "reliable youtube:a"],
        *player.played.borrow()
    );
    Ok(())
}

#[derive(Clone)]
struct NoRadio;

impl TrackCatalog for NoRadio {
    fn search(&self, _query: &str) -> Result<Vec<Track>, CatalogError> {
        Ok(Vec::new())
    }

    fn radio(&self, _seed: &Track) -> Result<Vec<Track>, CatalogError> {
        Err(CatalogError("offline".into()))
    }
}

#[test]
fn skips_a_track_that_cannot_be_played() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);
    playback.play(vec![track("a"), track("broken"), track("c")], 0)?;

    *player.finished.borrow_mut() = true;
    let failure = playback.advance_if_finished();
    *player.idle.borrow_mut() = true;
    let advanced = playback.advance_if_finished()?;

    assert!(failure.is_err());
    assert!(advanced);
    assert_eq!(vec!["youtube:a", "youtube:c"], *player.played.borrow());
    Ok(())
}

#[test]
fn stops_skipping_after_three_failures_in_a_row() {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);
    let broken = vec![track("broken"); 5];

    assert!(playback.play(broken, 0).is_err());
    *player.idle.borrow_mut() = true;
    assert!(playback.advance_if_finished().is_err());
    assert!(playback.advance_if_finished().is_err());

    assert!(matches!(playback.advance_if_finished(), Ok(false)));
}

#[test]
fn plays_a_track_added_to_an_empty_queue() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);

    assert!(playback.add(track("a"))?);
    assert!(!playback.add(track("b"))?);

    assert_eq!(vec!["youtube:a"], *player.played.borrow());
    Ok(())
}

#[test]
fn says_when_there_is_no_next_track() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player, AlwaysFirst);
    playback.play(vec![track("a")], 0)?;

    assert!(!playback.play_next()?);
    Ok(())
}

#[test]
fn waits_for_the_radio_when_skipping_the_last_track() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let radio = FixedRadio(vec![track("b")]);
    let mut playback = Playback::new(radio, UrlFromId, player.clone(), AlwaysFirst);
    playback.play(vec![track("a")], 0)?;

    assert!(playback.play_next()?);
    assert_eq!(vec!["youtube:a", "youtube:b"], *player.played.borrow());
    Ok(())
}

#[test]
fn drops_the_pending_radio_of_a_replaced_queue() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let radio = FixedRadio(vec![track("radio")]);
    let mut playback = Playback::new(radio, UrlFromId, player, AlwaysFirst);
    playback.play(vec![track("a")], 0)?;
    playback.prepare_next();

    playback.play(vec![track("b"), track("c")], 0)?;
    playback.advance_if_finished()?;

    assert_eq!(2, playback.queue().tracks().count());
    Ok(())
}

#[test]
fn drops_the_pending_radio_when_it_is_no_longer_wanted() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let radio = FixedRadio(vec![track("radio")]);
    let mut playback = Playback::new(radio, UrlFromId, player, AlwaysFirst);
    playback.play(vec![track("a")], 0)?;
    playback.prepare_next();

    playback.set_end_of_queue(EndOfQueue::Stop);

    assert!(!playback.play_next()?);
    assert_eq!(1, playback.queue().tracks().count());
    Ok(())
}

#[test]
fn reports_a_radio_that_cannot_be_loaded() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(NoRadio, UrlFromId, player, AlwaysFirst);
    playback.play(vec![track("a")], 0)?;

    assert!(matches!(
        playback.play_next(),
        Err(PlaybackError::Catalog(_))
    ));
    Ok(())
}

#[test]
fn seeks_within_the_current_track() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);
    playback.play(vec![track("a")], 0)?;

    playback.seek("youtube:a", Duration::from_secs(42))?;

    assert_eq!(Some(Duration::from_secs(42)), playback.position());
    Ok(())
}

#[test]
fn does_not_seek_past_the_end_of_the_track() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);
    let short = Track {
        duration: Some(Duration::from_secs(30)),
        ..track("a")
    };
    playback.play(vec![short], 0)?;

    playback.seek("youtube:a", Duration::from_secs(90))?;

    assert_eq!(Some(Duration::from_secs(30)), *player.position.borrow());
    Ok(())
}

#[test]
fn ignores_a_seek_meant_for_a_track_that_is_over() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);
    playback.play(vec![track("a"), track("b")], 0)?;
    playback.play_next()?;

    playback.seek("youtube:a", Duration::from_secs(42))?;

    assert_eq!(None, *player.position.borrow());
    Ok(())
}

#[test]
fn refuses_to_seek_when_nothing_plays() {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);

    let refused = playback.seek("youtube:a", Duration::from_secs(1));

    assert!(refused.is_err());
    assert_eq!(None, *player.position.borrow());
}

#[test]
fn has_no_position_once_stopped() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);
    playback.play(vec![track("a")], 0)?;
    *player.position.borrow_mut() = Some(Duration::from_secs(5));

    playback.stop();

    assert_eq!(None, playback.position());
    Ok(())
}

#[test]
fn sets_the_volume_of_the_player() -> Result<(), PlaybackError> {
    let player = RecordingPlayer::default();
    let mut playback = Playback::new(FixedRadio(vec![]), UrlFromId, player.clone(), AlwaysFirst);

    playback.set_volume(Volume::new(30))?;

    assert_eq!(Volume::new(30), playback.volume());
    assert_eq!(Volume::new(30), *player.volume.borrow());
    Ok(())
}
