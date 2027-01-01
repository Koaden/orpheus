//! Moving the listening from one device to another, as asked by the listener.

use orpheus_domain::{
    DeviceId, DeviceRegistry, Elsewhere, EventLog, PairedDevice, PeerChannel, PeerNetwork,
    Playback, SyncError, SyncMessage,
};

use super::exchange::{self, Peer};
use super::{SyncDevices, SyncDevicesError};

impl<N, L> SyncDevices<N, L>
where
    N: PeerNetwork,
    L: EventLog + DeviceRegistry + Clone,
{
    /// Pauses the other device and tells where it was, to go on here. None when it
    /// had nothing on its player.
    pub fn listen_here(
        &self,
        device: &DeviceId,
        own: Option<&Playback>,
    ) -> Result<Option<Playback>, SyncDevicesError> {
        let Some((mut channel, peer)) = self.call(&self.peer(device)?, own)? else {
            self.seen.forget(device);
            return Err(SyncError::Unreachable.into());
        };
        channel.send(&SyncMessage::HandOver)?;
        let SyncMessage::HandedOver(handed) = channel.receive()? else {
            return Err(exchange::out_of_turn().into());
        };
        // About to be played here, and no longer there.
        match &handed {
            Some(playback) => self.now_has(&peer, playback, false),
            None => self.seen.reached(&peer.device, None),
        }
        Ok(handed)
    }

    /// Makes the other device play what this one has. The caller then pauses.
    pub fn send_to(&self, device: &DeviceId, own: &Playback) -> Result<(), SyncDevicesError> {
        let Some((mut channel, peer)) = self.call(&self.peer(device)?, Some(own))? else {
            self.seen.forget(device);
            return Err(SyncError::Unreachable.into());
        };
        let sent = Playback {
            playing: true,
            ..own.clone()
        };
        channel.send(&SyncMessage::Play(sent.clone()))?;
        let SyncMessage::Playing = channel.receive()? else {
            return Err(exchange::out_of_turn().into());
        };
        self.now_has(&peer, &sent, true);
        Ok(())
    }

    fn now_has(&self, peer: &Peer, playback: &Playback, playing: bool) {
        let elsewhere = Elsewhere {
            device: peer.device.clone(),
            kind: peer.kind,
            playback: Playback {
                playing,
                ..playback.clone()
            },
        };
        self.seen.reached(&peer.device, Some(elsewhere));
    }

    fn peer(&self, device: &DeviceId) -> Result<PairedDevice, SyncDevicesError> {
        let paired = self.devices()?.into_iter().find(|one| one.id == *device);
        Ok(paired.ok_or(SyncError::Refused)?)
    }
}
