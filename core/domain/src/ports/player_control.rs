use crate::{Playback, SyncError};

/// This device's player, as a paired device may ask for it.
pub trait PlayerControl {
    /// Pauses, and tells what was on the player. None when nothing was.
    fn hand_over(&mut self) -> Result<Option<Playback>, SyncError>;
    fn play(&mut self, playback: &Playback) -> Result<(), SyncError>;
}
