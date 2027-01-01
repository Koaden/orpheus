use std::collections::BTreeMap;
use std::fmt;

use crate::{Playback, Randomness};

const CODE_DIGITS: usize = 6;

/// What tells one device from another, chosen by the device itself.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(String);

impl DeviceId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Computer,
    Phone,
}

/// A change made on a device, numbered by it and never edited.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub device: DeviceId,
    pub seq: u64,
    /// Orders the events of all devices, in milliseconds.
    pub stamp: u64,
    pub kind: String,
    pub payload: String,
}

/// What merging the events of another device brought.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Merged {
    /// How many events were not held yet.
    pub added: usize,
    /// Whether playlists or the collection are among what they changed.
    pub library_changed: bool,
}

/// The last event held of each device.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VersionVector(BTreeMap<DeviceId, u64>);

impl VersionVector {
    pub fn record(&mut self, device: DeviceId, seq: u64) {
        let last = self.0.entry(device).or_default();
        *last = seq.max(*last);
    }

    /// A device numbers its events without gaps, so its last one says which are held.
    pub fn covers(&self, device: &DeviceId, seq: u64) -> bool {
        self.0.get(device).is_some_and(|last| seq <= *last)
    }

    pub fn entries(&self) -> impl Iterator<Item = (&DeviceId, u64)> {
        self.0.iter().map(|(device, seq)| (device, *seq))
    }
}

impl FromIterator<(DeviceId, u64)> for VersionVector {
    fn from_iter<I: IntoIterator<Item = (DeviceId, u64)>>(entries: I) -> Self {
        let mut vector = Self::default();
        for (device, seq) in entries {
            vector.record(device, seq);
        }
        vector
    }
}

/// Shown by a device and typed on the other, to prove both are in the same hands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingCode(String);

impl PairingCode {
    pub fn draw(randomness: &mut impl Randomness) -> Self {
        let digit = |_| char::from(b'0' + u8::try_from(randomness.below(10)).unwrap_or(0));
        Self((0..CODE_DIGITS).map(digit).collect())
    }

    /// What was typed, spaces aside. None unless it can be a code.
    pub fn parse(typed: &str) -> Option<Self> {
        let digits: String = typed.chars().filter(|c| !c.is_whitespace()).collect();
        let code = digits.len() == CODE_DIGITS && digits.bytes().all(|b| b.is_ascii_digit());
        code.then_some(Self(digits))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The secret two paired devices share.
#[derive(Clone, PartialEq, Eq)]
pub struct SyncKey(pub [u8; 32]);

/// Kept out of logs.
impl fmt::Debug for SyncKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SyncKey")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairedDevice {
    pub id: DeviceId,
    pub kind: DeviceKind,
    pub key: SyncKey,
    /// Seconds since 1970 of the last exchange.
    pub synced: Option<u64>,
}

/// The version of what two devices say to each other.
pub const SYNC_PROTOCOL: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncMessage {
    Hello {
        protocol: u32,
        device: DeviceId,
        kind: DeviceKind,
        known: VersionVector,
        playback: Option<Playback>,
    },
    Events(Vec<Event>),
    /// Asked after the greeting, in place of events: pause, and say where you were.
    HandOver,
    HandedOver(Option<Playback>),
    /// Asked after the greeting, in place of events: play this.
    Play(Playback),
    Playing,
    /// Asked after the greeting, in place of events: forget the caller.
    Unpair,
}
