use std::time::Duration;

use crate::{PlayerError, StreamUrl, Track};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerStatus {
    Idle,
    Playing,
    Finished,
    Failed,
}

pub trait AudioPlayer {
    /// The track is what a player can show of the stream it is given.
    fn play(&mut self, track: &Track, url: &StreamUrl) -> Result<(), PlayerError>;
    fn toggle_pause(&mut self) -> Result<(), PlayerError>;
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
