use std::time::Duration;

use crate::models::{DeviceId, DeviceKind, QueueSnapshot};

/// What a device has on its player, as told to the others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playback {
    pub queue: QueueSnapshot,
    /// How far into the current track.
    pub position: Duration,
    pub playing: bool,
}

/// What another device has on its player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elsewhere {
    pub device: DeviceId,
    pub kind: DeviceKind,
    pub playback: Playback,
}

impl Elsewhere {
    /// Which of the other devices to propose listening to here, if any: one that
    /// plays, and nothing while this one does.
    pub fn offered<'a>(
        playing_here: bool,
        others: impl IntoIterator<Item = &'a Self>,
    ) -> Option<&'a Self> {
        if playing_here {
            return None;
        }
        others.into_iter().find(|other| other.playback.playing)
    }
}
