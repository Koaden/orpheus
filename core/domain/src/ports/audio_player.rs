use std::time::Duration;

use crate::{PlayerError, StreamUrl, Track, Volume};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerStatus {
    Idle,
    Playing,
    Finished,
    Failed,
}

pub trait AudioPlayer {
    /// The track is what a player can show of the stream it is given.
    fn play(&mut self, track: &Track, url: &StreamUrl, from: Duration) -> Result<(), PlayerError>;
    fn toggle_pause(&mut self) -> Result<(), PlayerError>;
    /// Also true when paused from outside the app. None while the player cannot tell.
    fn paused(&self) -> Option<bool>;
    fn stop(&mut self);
    /// Silences a track that another one is about to replace.
    fn interrupt(&mut self) {
        self.stop();
    }
    fn status(&mut self) -> PlayerStatus;
    /// How far into the track it is. None while the player cannot tell.
    fn position(&mut self) -> Option<Duration>;
    fn seek(&mut self, position: Duration) -> Result<(), PlayerError>;
}

/// A player with a volume of its own, where the device has none for it.
pub trait VolumeControl {
    fn volume(&self) -> Volume;
    /// Also applies to the tracks played afterwards.
    fn set_volume(&mut self, volume: Volume) -> Result<(), PlayerError>;
}
