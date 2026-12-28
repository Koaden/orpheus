use std::thread;
use std::time::{Duration, Instant};

use orpheus_domain::{AudioPlayer, PlayerError, PlayerStatus, StreamUrl};
use orpheus_infrastructure::MpvPlayer;
use orpheus_tests::track;

const FAKE_MPV: &str = include_str!("../fakes/fake_mpv.py");

fn player() -> MpvPlayer {
    MpvPlayer::with_command("python", vec!["-c".into(), FAKE_MPV.into()])
}

fn playing(behaviour: &str) -> Result<MpvPlayer, PlayerError> {
    let mut player = player();
    player.play(&track("a"), &StreamUrl(behaviour.into()))?;
    Ok(player)
}

fn status_once_over(player: &mut MpvPlayer) -> PlayerStatus {
    let deadline = Instant::now() + Duration::from_secs(10);
    while player.status() == PlayerStatus::Playing && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
    }
    player.status()
}

#[test]
fn is_idle_before_playing_anything() {
    assert_eq!(PlayerStatus::Idle, player().status());
}

#[test]
fn says_when_a_track_is_over() -> Result<(), PlayerError> {
    let mut player = playing("ends")?;

    assert_eq!(PlayerStatus::Finished, status_once_over(&mut player));
    Ok(())
}

#[test]
fn says_when_a_track_could_not_be_played() -> Result<(), PlayerError> {
    let mut player = playing("refused")?;

    assert_eq!(PlayerStatus::Failed, status_once_over(&mut player));
    Ok(())
}

#[test]
fn is_idle_once_stopped() -> Result<(), PlayerError> {
    let mut player = playing("lasts")?;
    assert_eq!(PlayerStatus::Playing, player.status());

    player.stop();

    assert_eq!(PlayerStatus::Idle, player.status());
    Ok(())
}

#[test]
fn sends_the_pause_command_to_the_running_track() -> Result<(), PlayerError> {
    let mut player = playing("waits-for-pause")?;

    player.toggle_pause()?;

    assert_eq!(PlayerStatus::Finished, status_once_over(&mut player));
    Ok(())
}

#[test]
fn refuses_to_pause_when_nothing_plays() {
    assert!(player().toggle_pause().is_err());
}

#[test]
fn reports_a_player_that_cannot_be_started() {
    let mut player = MpvPlayer::with_command("no-such-program", Vec::new());

    assert!(player.play(&track("a"), &StreamUrl("ends".into())).is_err());
}
