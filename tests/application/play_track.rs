use std::error::Error;
use std::time::Duration;

use orpheus_domain::Volume;
use orpheus_tests::{track, track_id};

use crate::fakes::{RecordingPlayer, searched};

#[test]
fn tells_the_player_which_track_it_plays() -> Result<(), Box<dyn Error>> {
    let player = RecordingPlayer::default();
    let mut session = searched(vec![track("a"), track("b")], &player)?;

    session.play_from(1)?;

    assert_eq!(vec!["b"], *player.shown.borrow());
    Ok(())
}

#[test]
fn retries_a_refused_track_once_with_a_reliable_stream() -> Result<(), Box<dyn Error>> {
    let player = RecordingPlayer::default();
    let mut session = searched(vec![track("a")], &player)?;
    session.play(0)?;

    *player.failed.borrow_mut() = true;
    session.advance_if_finished()?;
    *player.failed.borrow_mut() = true;
    let second_failure = session.advance_if_finished();

    assert!(second_failure.is_err());
    assert_eq!(
        vec!["youtube:a", "reliable youtube:a"],
        *player.played.borrow()
    );
    Ok(())
}

#[test]
fn says_whether_the_current_track_is_paused() -> Result<(), Box<dyn Error>> {
    let mut session = searched(vec![track("a")], &RecordingPlayer::default())?;
    session.play(0)?;

    session.toggle_pause()?;

    assert_eq!(Some(true), session.play_track().paused());
    Ok(())
}

#[test]
fn has_nothing_paused_once_stopped() -> Result<(), Box<dyn Error>> {
    let mut session = searched(vec![track("a")], &RecordingPlayer::default())?;
    session.play(0)?;

    session.play_track_mut().stop();

    assert_eq!(None, session.play_track().paused());
    Ok(())
}

#[test]
fn seeks_within_the_current_track() -> Result<(), Box<dyn Error>> {
    let mut session = searched(vec![track("a")], &RecordingPlayer::default())?;
    session.play(0)?;

    session
        .play_track_mut()
        .seek(&track_id("a"), Duration::from_secs(42))?;

    let position = session.play_track_mut().position();
    assert_eq!(Some(Duration::from_secs(42)), position);
    Ok(())
}

#[test]
fn does_not_seek_past_the_end_of_the_track() -> Result<(), Box<dyn Error>> {
    let player = RecordingPlayer::default();
    let mut short = track("a");
    short.duration = Some(Duration::from_secs(30));
    let mut session = searched(vec![short], &player)?;
    session.play(0)?;

    session
        .play_track_mut()
        .seek(&track_id("a"), Duration::from_secs(90))?;

    assert_eq!(Some(Duration::from_secs(30)), *player.position.borrow());
    Ok(())
}

#[test]
fn ignores_a_seek_meant_for_a_track_that_is_over() -> Result<(), Box<dyn Error>> {
    let player = RecordingPlayer::default();
    let mut session = searched(vec![track("a"), track("b")], &player)?;
    session.play_from(0)?;
    session.play_next()?;

    session
        .play_track_mut()
        .seek(&track_id("a"), Duration::from_secs(42))?;

    assert_eq!(None, *player.position.borrow());
    Ok(())
}

#[test]
fn refuses_to_seek_when_nothing_plays() -> Result<(), Box<dyn Error>> {
    let player = RecordingPlayer::default();
    let mut session = searched(vec![track("a")], &player)?;

    let refused = session
        .play_track_mut()
        .seek(&track_id("a"), Duration::from_secs(1));

    assert!(refused.is_err());
    assert_eq!(None, *player.position.borrow());
    Ok(())
}

#[test]
fn has_no_position_once_stopped() -> Result<(), Box<dyn Error>> {
    let player = RecordingPlayer::default();
    let mut session = searched(vec![track("a")], &player)?;
    session.play(0)?;
    *player.position.borrow_mut() = Some(Duration::from_secs(5));

    session.play_track_mut().stop();

    assert_eq!(None, session.play_track_mut().position());
    Ok(())
}

#[test]
fn sets_the_volume_of_the_player() -> Result<(), Box<dyn Error>> {
    let player = RecordingPlayer::default();
    let mut session = searched(vec![track("a")], &player)?;

    session.play_track_mut().set_volume(Volume::new(30))?;

    assert_eq!(Volume::new(30), session.play_track().volume());
    assert_eq!(Volume::new(30), *player.volume.borrow());
    Ok(())
}
