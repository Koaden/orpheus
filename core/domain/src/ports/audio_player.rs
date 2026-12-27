use crate::{PlayerError, StreamUrl};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerStatus {
    Idle,
    Playing,
    Finished,
    Failed,
}

pub trait AudioPlayer {
    fn play(&mut self, url: &StreamUrl) -> Result<(), PlayerError>;
    fn toggle_pause(&mut self) -> Result<(), PlayerError>;
    fn stop(&mut self);
    fn status(&mut self) -> PlayerStatus;
}
