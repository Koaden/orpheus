use orpheus_domain::{Playback, PlayerControl, SyncError};

/// A player that remembers what it was asked.
#[derive(Default)]
pub struct AskedPlayer {
    /// What it has, given away when asked.
    pub has: Option<Playback>,
    pub played: Vec<Playback>,
}

impl PlayerControl for AskedPlayer {
    fn hand_over(&mut self) -> Result<Option<Playback>, SyncError> {
        Ok(self.has.clone())
    }

    fn play(&mut self, playback: &Playback) -> Result<(), SyncError> {
        self.played.push(playback.clone());
        Ok(())
    }
}
