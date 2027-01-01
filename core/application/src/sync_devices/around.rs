//! The other devices as last seen, which no library keeps: it is only true for a
//! while.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use orpheus_domain::{DeviceId, DeviceKind, Elsewhere};

/// A paired device, and what is known of it right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Around {
    pub device: DeviceId,
    pub kind: DeviceKind,
    /// Whether it answered the last time it was called, or called since.
    pub reached: bool,
    pub playing: bool,
}

/// The devices reached, each with what it has on its player.
#[derive(Debug, Clone, Default)]
pub(super) struct Sightings(Arc<Mutex<BTreeMap<DeviceId, Option<Elsewhere>>>>);

impl Sightings {
    pub(super) fn reached(&self, device: &DeviceId, playback: Option<Elsewhere>) {
        self.locked().insert(device.clone(), playback);
    }

    /// Nothing known of it still holds.
    pub(super) fn forget(&self, device: &DeviceId) {
        self.locked().remove(device);
    }

    pub(super) fn around(&self, device: DeviceId, kind: DeviceKind) -> Around {
        let seen = self.locked();
        let reached = seen.get(&device);
        let playing = reached
            .and_then(Option::as_ref)
            .is_some_and(|elsewhere| elsewhere.playback.playing);
        Around {
            reached: reached.is_some(),
            playing,
            device,
            kind,
        }
    }

    pub(super) fn offered(&self, playing_here: bool) -> Option<Elsewhere> {
        let seen = self.locked();
        let others = seen.values().flatten();
        Elsewhere::offered(playing_here, others).cloned()
    }

    fn locked(&self) -> MutexGuard<'_, BTreeMap<DeviceId, Option<Elsewhere>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
