//! What two devices say to each other. They take turns, so that neither ever writes
//! while the other does: both greet, then the caller sends its events or asks for
//! the player.

use orpheus_domain::{
    DeviceId, DeviceKind, DeviceRegistry, Elsewhere, Event, EventLog, Merged, PeerChannel,
    Playback, SYNC_PROTOCOL, SyncError, SyncMessage, VersionVector,
};

use super::SyncDevicesError;

/// What the other device said of itself.
pub(super) struct Peer {
    pub(super) device: DeviceId,
    pub(super) kind: DeviceKind,
    known: VersionVector,
    playback: Option<Playback>,
}

impl Peer {
    pub(super) fn elsewhere(&self) -> Option<Elsewhere> {
        let playback = self.playback.clone()?;
        Some(Elsewhere {
            device: self.device.clone(),
            kind: self.kind,
            playback,
        })
    }
}

/// The greeting of the side that called.
pub(super) fn greet<C: PeerChannel, L: EventLog + DeviceRegistry>(
    channel: &mut C,
    library: &L,
    kind: DeviceKind,
    own: Option<&Playback>,
) -> Result<Peer, SyncDevicesError> {
    channel.send(&hello(library, kind, own)?)?;
    Ok(greeted(channel)?)
}

/// The greeting of the side that was called.
pub(super) fn greet_back<C: PeerChannel, L: EventLog + DeviceRegistry>(
    channel: &mut C,
    library: &L,
    kind: DeviceKind,
    own: Option<&Playback>,
) -> Result<Peer, SyncDevicesError> {
    let greeting = greeted(channel);
    // Said even to a device it will not understand, so that it knows why.
    channel.send(&hello(library, kind, own)?)?;
    Ok(greeting?)
}

/// The caller's exchange of events. Returns what it brought.
pub(super) fn trade<C: PeerChannel, L: EventLog>(
    channel: &mut C,
    library: &mut L,
    peer: &Peer,
) -> Result<Merged, SyncDevicesError> {
    channel.send(&SyncMessage::Events(library.events_beyond(&peer.known)?))?;
    let SyncMessage::Events(events) = channel.receive()? else {
        return Err(out_of_turn().into());
    };
    Ok(library.merge(&events)?)
}

/// The answer to the events the caller sent. Returns what they brought, and whether
/// the answer left: they are merged either way.
pub(super) fn trade_back<C: PeerChannel, L: EventLog>(
    channel: &mut C,
    library: &mut L,
    peer: &Peer,
    events: &[Event],
) -> Result<(Merged, Result<(), SyncError>), SyncDevicesError> {
    let missing = library.events_beyond(&peer.known)?;
    let merged = library.merge(events)?;
    Ok((merged, channel.send(&SyncMessage::Events(missing))))
}

pub(super) fn out_of_turn() -> SyncError {
    SyncError::Failed("a message out of turn".into())
}

fn hello<L: EventLog + DeviceRegistry>(
    library: &L,
    kind: DeviceKind,
    own: Option<&Playback>,
) -> Result<SyncMessage, SyncDevicesError> {
    Ok(SyncMessage::Hello {
        protocol: SYNC_PROTOCOL,
        device: library.own_device()?,
        kind,
        known: library.known()?,
        playback: own.cloned(),
    })
}

fn greeted(channel: &mut impl PeerChannel) -> Result<Peer, SyncError> {
    match channel.receive()? {
        SyncMessage::Hello {
            protocol: SYNC_PROTOCOL,
            device,
            kind,
            known,
            playback,
        } => Ok(Peer {
            device,
            kind,
            known,
            playback,
        }),
        SyncMessage::Hello { .. } => Err(SyncError::Incompatible),
        _ => Err(out_of_turn()),
    }
}
