use std::time::Duration;

use orpheus_domain::{
    DeviceId, DeviceKind, DeviceRegistry, Elsewhere, EventLog, Merged, PairedDevice, PairingCode,
    PeerChannel, PeerNetwork, Playback, PlayerControl, SyncError, SyncKey, SyncMessage,
};

pub use around::Around;
pub use error::SyncDevicesError;

use around::Sightings;
use exchange::Peer;

mod around;
mod error;
mod exchange;
mod handover;

/// How long without news before asking the devices around for theirs.
const BETWEEN_ROUNDS: Duration = Duration::from_secs(15);
/// The same when none answered, to spare the battery.
const BETWEEN_ROUNDS_ALONE: Duration = Duration::from_secs(60);

/// What a round of sync with the paired devices came to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Synced {
    /// How many devices were around.
    pub reached: usize,
    /// How many events this device did not have.
    pub received: usize,
    /// Whether they changed playlists or the collection.
    pub library_changed: bool,
}

impl Synced {
    /// How long to wait before the next round, news aside.
    pub fn pause(&self) -> Duration {
        if self.reached > 0 {
            BETWEEN_ROUNDS
        } else {
            BETWEEN_ROUNDS_ALONE
        }
    }

    fn of(merged: Merged) -> Self {
        let mut synced = Self::default();
        synced.add(merged);
        synced
    }

    fn add(&mut self, merged: Merged) {
        self.reached += 1;
        self.received += merged.added;
        self.library_changed |= merged.library_changed;
    }
}

/// Pairs devices, and hands each what the others did.
#[derive(Clone)]
pub struct SyncDevices<N, L> {
    network: N,
    library: L,
    /// What this device is, as told to the others.
    kind: DeviceKind,
    seen: Sightings,
}

impl<N, L> SyncDevices<N, L>
where
    N: PeerNetwork,
    L: EventLog + DeviceRegistry + Clone,
{
    pub fn new(network: N, library: L, kind: DeviceKind) -> Self {
        Self {
            network,
            library,
            kind,
            seen: Sightings::default(),
        }
    }

    pub fn devices(&self) -> Result<Vec<PairedDevice>, SyncDevicesError> {
        Ok(self.library.paired_devices()?)
    }

    /// The paired devices, and what is known of them right now.
    pub fn around(&self) -> Result<Vec<Around>, SyncDevicesError> {
        let devices = self.devices()?.into_iter();
        Ok(devices
            .map(|paired| self.seen.around(paired.id, paired.kind))
            .collect())
    }

    /// The other device whose listening to propose to this one, if any.
    pub fn offered(&self, playing_here: bool) -> Option<Elsewhere> {
        self.seen.offered(playing_here)
    }

    /// Forgets the device here, and on it too when it is around.
    pub fn forget(&self, device: &DeviceId) -> Result<(), SyncDevicesError> {
        let peer = self.devices()?.into_iter().find(|peer| peer.id == *device);
        self.library.clone().forget_device(device)?;
        self.seen.forget(device);
        if let Some(peer) = peer {
            // One out of reach is still forgotten here, and refused from now on.
            self.unpair(&peer).ok();
        }
        Ok(())
    }

    fn unpair(&self, peer: &PairedDevice) -> Result<(), SyncDevicesError> {
        if let Some((mut channel, _)) = self.call(peer, None)? {
            channel.send(&SyncMessage::Unpair)?;
        }
        Ok(())
    }

    /// Waits for the device the code is typed on, then pairs and syncs with it.
    pub fn offer_pairing(
        &self,
        code: &PairingCode,
        own: Option<&Playback>,
    ) -> (Synced, Option<SyncDevicesError>) {
        or_nothing(self.offered_pairing(code, own))
    }

    fn offered_pairing(
        &self,
        code: &PairingCode,
        own: Option<&Playback>,
    ) -> Result<Exchanged, SyncDevicesError> {
        let (mut channel, key) = self.network.offer_pairing(code)?;
        let mut library = self.library.clone();
        let peer = exchange::greet_back(&mut channel, &library, self.kind, own)?;
        let SyncMessage::Events(events) = channel.receive()? else {
            return Err(exchange::out_of_turn().into());
        };
        let (merged, told) = exchange::trade_back(&mut channel, &mut library, &peer, &events)?;
        match told {
            Ok(()) => Ok((self.pair(&peer, merged, key)?, None)),
            Err(error) => Ok((Synced::of(merged), Some(error.into()))),
        }
    }

    pub fn cancel_pairing(&self) {
        self.network.cancel_pairing();
    }

    /// Pairs and syncs with the device showing the code typed.
    pub fn join_pairing(
        &self,
        typed: &str,
        own: Option<&Playback>,
    ) -> Result<Synced, SyncDevicesError> {
        let code = PairingCode::parse(typed).ok_or(SyncError::Refused)?;
        let (mut channel, key) = self.network.join_pairing(&code)?;
        let mut library = self.library.clone();
        let peer = exchange::greet(&mut channel, &library, self.kind, own)?;
        let merged = exchange::trade(&mut channel, &mut library, &peer)?;
        self.pair(&peer, merged, key)
    }

    fn pair(&self, peer: &Peer, merged: Merged, key: SyncKey) -> Result<Synced, SyncDevicesError> {
        let mut library = self.library.clone();
        library.pair_device(&PairedDevice {
            id: peer.device.clone(),
            kind: peer.kind,
            key,
            synced: None,
        })?;
        library.mark_synced(&peer.device)?;
        self.seen.reached(&peer.device, peer.elsewhere());
        Ok(Synced::of(merged))
    }

    /// Syncs with every paired device around. One failing does not keep the others
    /// from being synced: the first failure is told once all were tried.
    pub fn sync(&self, own: Option<&Playback>) -> (Synced, Option<SyncDevicesError>) {
        let mut synced = Synced::default();
        let peers = match self.devices() {
            Ok(peers) => peers,
            Err(error) => return (synced, Some(error)),
        };
        let mut failure = None;
        for peer in peers {
            match self.sync_with(&peer, own) {
                Ok(Some(merged)) => synced.add(merged),
                Ok(None) => self.seen.forget(&peer.id),
                Err(error) => {
                    self.seen.forget(&peer.id);
                    failure.get_or_insert(error);
                }
            }
        }
        (synced, failure)
    }

    /// What it brought this one. None when the device is not around.
    fn sync_with(
        &self,
        peer: &PairedDevice,
        own: Option<&Playback>,
    ) -> Result<Option<Merged>, SyncDevicesError> {
        let Some((mut channel, said)) = self.call(peer, own)? else {
            return Ok(None);
        };
        let mut library = self.library.clone();
        let merged = exchange::trade(&mut channel, &mut library, &said)?;
        library.mark_synced(&peer.id)?;
        self.seen.reached(&peer.id, said.elsewhere());
        Ok(Some(merged))
    }

    /// Connects and greets. None when the device is not around.
    fn call(
        &self,
        peer: &PairedDevice,
        own: Option<&Playback>,
    ) -> Result<Option<(N::Channel, Peer)>, SyncDevicesError> {
        let device = self.library.own_device()?;
        let Some(mut channel) = self.network.connect(&device, peer)? else {
            return Ok(None);
        };
        let said = exchange::greet(&mut channel, &self.library, self.kind, own)?;
        ensure_is(&said, &peer.id)?;
        Ok(Some((channel, said)))
    }

    /// Waits for someone to call, to be answered with [`Self::answer`]. Who it is
    /// only shows there, so that a slow caller delays no other.
    pub fn wait_for_call(&self) -> Result<N::Incoming, SyncDevicesError> {
        Ok(self.network.wait_for_call()?)
    }

    /// Syncs with the paired device which called, gives it the player it asks for,
    /// or forgets it.
    /// What was merged before a failure is still told.
    pub fn answer(
        &self,
        incoming: N::Incoming,
        own: Option<&Playback>,
        player: &mut impl PlayerControl,
    ) -> (Synced, Option<SyncDevicesError>) {
        or_nothing(self.answered(incoming, own, player))
    }

    fn answered(
        &self,
        incoming: N::Incoming,
        own: Option<&Playback>,
        player: &mut impl PlayerControl,
    ) -> Result<Exchanged, SyncDevicesError> {
        // Read at the time of the call: devices are paired and forgotten meanwhile.
        let key_of = |device: &DeviceId| {
            let peers = self.library.paired_devices().ok()?;
            let peer = peers.into_iter().find(|peer| peer.id == *device);
            peer.map(|peer| peer.key)
        };
        let (device, mut channel) = self.network.accept(incoming, &key_of)?;
        let mut library = self.library.clone();
        let peer = exchange::greet_back(&mut channel, &library, self.kind, own)?;
        ensure_is(&peer, &device)?;
        let mut merged = Merged::default();
        let mut elsewhere = peer.elsewhere();
        match channel.receive()? {
            SyncMessage::Events(events) => {
                let (brought, told) =
                    exchange::trade_back(&mut channel, &mut library, &peer, &events)?;
                if let Err(error) = told {
                    return Ok((Synced::of(brought), Some(error.into())));
                }
                merged = brought;
                library.mark_synced(&device)?;
            }
            SyncMessage::HandOver => {
                let handed = player.hand_over()?;
                channel.send(&SyncMessage::HandedOver(handed.clone()))?;
                // It goes on there.
                elsewhere = handed.map(|playback| Elsewhere {
                    device: device.clone(),
                    kind: peer.kind,
                    playback: Playback {
                        playing: true,
                        ..playback
                    },
                });
            }
            SyncMessage::Play(playback) => {
                player.play(&playback)?;
                channel.send(&SyncMessage::Playing)?;
                if let Some(elsewhere) = &mut elsewhere {
                    elsewhere.playback.playing = false;
                }
            }
            SyncMessage::Unpair => {
                library.forget_device(&device)?;
                self.seen.forget(&device);
                return Ok((Synced::of(merged), None));
            }
            _ => return Err(exchange::out_of_turn().into()),
        }
        self.seen.reached(&device, elsewhere);
        Ok((Synced::of(merged), None))
    }
}

/// What an exchange brought, and what cut it short.
type Exchanged = (Synced, Option<SyncDevicesError>);

fn or_nothing(exchanged: Result<Exchanged, SyncDevicesError>) -> Exchanged {
    exchanged.unwrap_or_else(|error| (Synced::default(), Some(error)))
}

/// A key opens the door to the device it was shared with, and no other.
fn ensure_is(peer: &Peer, expected: &DeviceId) -> Result<(), SyncError> {
    if peer.device == *expected {
        Ok(())
    } else {
        Err(SyncError::Refused)
    }
}
