use std::thread;
use std::time::Duration;

use orpheus_application::{Listening, ListeningError};
use orpheus_domain::{EndOfQueue, Track};
use orpheus_tests::{AlwaysFirst, track};

use crate::fakes::{FixedRadio, RecordingPlayer, UrlFromId};

type Session = Listening<FixedRadio, UrlFromId, RecordingPlayer, AlwaysFirst>;

/// A session whose search finds the tracks `a` and `b`.
fn searched(player: RecordingPlayer) -> Result<Session, ListeningError> {
    let catalog = FixedRadio(vec![track("a"), track("b")]);
    let mut listening = Listening::new(catalog, UrlFromId, player, AlwaysFirst);
    listening.search("query")?;
    Ok(listening)
}

fn queued(listening: &Session) -> Vec<&Track> {
    listening.queue().tracks().collect()
}

#[test]
fn plays_the_picked_result_alone() -> Result<(), ListeningError> {
    let player = RecordingPlayer::default();
    let mut listening = searched(player.clone())?;

    listening.play(1)?;

    assert_eq!(vec![&track("b")], queued(&listening));
    assert_eq!(vec!["youtube:b"], *player.played.borrow());
    Ok(())
}

#[test]
fn plays_the_results_as_a_playlist_from_the_picked_one() -> Result<(), ListeningError> {
    let player = RecordingPlayer::default();
    let mut listening = searched(player.clone())?;

    listening.play_from(1)?;

    assert_eq!(vec![&track("a"), &track("b")], queued(&listening));
    assert_eq!(vec!["youtube:b"], *player.played.borrow());
    Ok(())
}

#[test]
fn refuses_a_result_that_is_not_there() -> Result<(), ListeningError> {
    let mut listening = searched(RecordingPlayer::default())?;

    assert!(matches!(
        listening.play_from(2),
        Err(ListeningError::UnknownResult)
    ));
    assert!(matches!(
        listening.add(2),
        Err(ListeningError::UnknownResult)
    ));
    Ok(())
}

#[test]
fn starts_an_added_result_when_nothing_was_queued() -> Result<(), ListeningError> {
    let player = RecordingPlayer::default();
    let mut listening = searched(player.clone())?;

    assert!(listening.add(1)?);

    assert_eq!(vec!["youtube:b"], *player.played.borrow());
    Ok(())
}

#[test]
fn only_queues_an_added_result_behind_the_current_one() -> Result<(), ListeningError> {
    let player = RecordingPlayer::default();
    let mut listening = searched(player.clone())?;
    listening.play(0)?;

    assert!(!listening.add(1)?);

    assert_eq!(vec![&track("a"), &track("b")], queued(&listening));
    assert_eq!(vec!["youtube:a"], *player.played.borrow());
    Ok(())
}

#[test]
fn loads_the_radio_as_soon_as_the_last_track_starts() -> Result<(), ListeningError> {
    let mut listening = searched(RecordingPlayer::default())?;

    listening.play(0)?;

    for _ in 0..200 {
        listening.advance_if_finished()?;
        if queued(&listening).len() > 1 {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(vec![&track("a"), &track("b")], queued(&listening));
    Ok(())
}

#[test]
fn plays_nothing_once_stopped() -> Result<(), ListeningError> {
    let mut listening = searched(RecordingPlayer::default())?;
    listening.play(0)?;
    assert_eq!(Some(&track("a")), listening.now_playing());

    listening.stop();

    assert_eq!(None, listening.now_playing());
    Ok(())
}

#[test]
fn plays_nothing_once_the_queue_is_over() -> Result<(), ListeningError> {
    let player = RecordingPlayer::default();
    let mut listening = searched(player.clone())?;
    listening.set_end_of_queue(EndOfQueue::Stop);
    listening.play(0)?;

    *player.finished.borrow_mut() = true;
    listening.advance_if_finished()?;

    assert_eq!(None, listening.now_playing());
    Ok(())
}
