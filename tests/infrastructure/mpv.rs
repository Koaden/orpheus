use std::thread;
use std::time::{Duration, Instant};

use orpheus_domain::{AudioPlayer, PlayerError, PlayerStatus, StreamUrl, Volume, VolumeControl};
use orpheus_infrastructure::MpvAudioPlayer;
use orpheus_tests::track;

const FAKE_MPV: &str = include_str!("../fakes/fake_mpv.py");

fn player() -> MpvAudioPlayer {
    MpvAudioPlayer::with_command("python", vec!["-c".into(), FAKE_MPV.into()])
}

fn playing(behaviour: &str) -> Result<MpvAudioPlayer, PlayerError> {
    let mut player = player();
    player.play(&track("a"), &StreamUrl(behaviour.into()), Duration::ZERO)?;
    Ok(player)
}

fn status_once_over(player: &mut MpvAudioPlayer) -> PlayerStatus {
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
    let mut player = playing("expects cycle")?;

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
    let mut player = MpvAudioPlayer::with_command("no-such-program", Vec::new());

    assert!(
        player
            .play(&track("a"), &StreamUrl("ends".into()), Duration::ZERO)
            .is_err()
    );
}

#[test]
fn asks_the_running_track_how_far_it_is() -> Result<(), PlayerError> {
    let mut player = playing("answers 12.5")?;

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut position = None;
    while position.is_none() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
        position = player.position();
    }

    assert_eq!(Some(Duration::from_millis(12_500)), position);
    Ok(())
}

#[test]
fn asks_the_running_track_whether_it_is_paused() -> Result<(), PlayerError> {
    let player = playing("answers true")?;

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut paused = None;
    while paused.is_none() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
        paused = player.paused();
    }

    assert_eq!(Some(true), paused);
    Ok(())
}

#[test]
fn does_not_wait_for_an_mpv_that_stopped_answering() -> Result<(), PlayerError> {
    let mut player = playing("silent")?;

    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(2) {
        assert_eq!(None, player.position());
        thread::sleep(Duration::from_millis(20));
    }

    assert!(started.elapsed() < Duration::from_secs(10));
    Ok(())
}

#[test]
fn has_no_position_before_playing_anything() {
    assert_eq!(None, player().position());
}

#[test]
fn sends_the_seek_command_to_the_running_track() -> Result<(), PlayerError> {
    let mut player = playing(r#"expects ["seek",30.0,"absolute"]"#)?;

    player.seek(Duration::from_secs(30))?;

    assert_eq!(PlayerStatus::Finished, status_once_over(&mut player));
    Ok(())
}

#[test]
fn sends_the_volume_to_the_running_track() -> Result<(), PlayerError> {
    let mut player = playing("expects volume")?;

    player.set_volume(Volume::new(30))?;

    assert_eq!(PlayerStatus::Finished, status_once_over(&mut player));
    Ok(())
}

#[test]
fn starts_the_next_tracks_at_the_chosen_volume() -> Result<(), PlayerError> {
    let mut player = player();
    player.set_volume(Volume::new(30))?;

    player.play(
        &track("a"),
        &StreamUrl("started with --volume=30".into()),
        Duration::ZERO,
    )?;

    assert_eq!(PlayerStatus::Finished, status_once_over(&mut player));
    Ok(())
}
