use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use orpheus_domain::{
    DeviceId, DeviceKind, DeviceRegistry, Event, EventLog, LibraryError, Merged, PairedDevice,
    PairingCode, PeerChannel, PeerNetwork, SYNC_PROTOCOL, SyncError, SyncKey, SyncMessage,
    VersionVector,
};

pub fn device(id: &str) -> DeviceId {
    DeviceId::new(id)
}

pub fn event(device_id: &str, seq: u64) -> Event {
    Event {
        device: device(device_id),
        seq,
        stamp: seq,
        kind: "liked".into(),
        payload: "{}".into(),
    }
}

pub fn paired(id: &str) -> PairedDevice {
    PairedDevice {
        id: device(id),
        kind: DeviceKind::Phone,
        key: SyncKey([1; 32]),
        synced: None,
    }
}

/// What a device holding these events opens with.
pub fn hello(id: &str, events: &[Event]) -> SyncMessage {
    SyncMessage::Hello {
        protocol: SYNC_PROTOCOL,
        device: device(id),
        kind: DeviceKind::Phone,
        known: events
            .iter()
            .map(|event| (event.device.clone(), event.seq))
            .collect(),
        playback: None,
    }
}

/// The events and paired devices of a device called `here`.
#[derive(Clone, Default)]
pub struct MemoryEvents {
    pub events: Rc<RefCell<Vec<Event>>>,
    pub paired: Rc<RefCell<Vec<PairedDevice>>>,
    pub synced: Rc<RefCell<Vec<DeviceId>>>,
}

impl EventLog for MemoryEvents {
    fn known(&self) -> Result<VersionVector, LibraryError> {
        let events = self.events.borrow();
        Ok(events
            .iter()
            .map(|event| (event.device.clone(), event.seq))
            .collect())
    }

    fn events_beyond(&self, known: &VersionVector) -> Result<Vec<Event>, LibraryError> {
        let events = self.events.borrow();
        Ok(events
            .iter()
            .filter(|event| !known.covers(&event.device, event.seq))
            .cloned()
            .collect())
    }

    fn merge(&mut self, events: &[Event]) -> Result<Merged, LibraryError> {
        let known = self.known()?;
        let new = events
            .iter()
            .filter(|event| !known.covers(&event.device, event.seq));
        let new: Vec<Event> = new.cloned().collect();
        let merged = Merged {
            added: new.len(),
            library_changed: new.iter().any(|event| event.kind == "liked"),
        };
        self.events.borrow_mut().extend(new);
        Ok(merged)
    }
}

impl DeviceRegistry for MemoryEvents {
    fn own_device(&self) -> Result<DeviceId, LibraryError> {
        Ok(device("here"))
    }

    fn paired_devices(&self) -> Result<Vec<PairedDevice>, LibraryError> {
        Ok(self.paired.borrow().clone())
    }

    fn pair_device(&mut self, paired: &PairedDevice) -> Result<(), LibraryError> {
        self.forget_device(&paired.id)?;
        self.paired.borrow_mut().push(paired.clone());
        Ok(())
    }

    fn forget_device(&mut self, device: &DeviceId) -> Result<(), LibraryError> {
        self.paired.borrow_mut().retain(|kept| kept.id != *device);
        Ok(())
    }

    fn mark_synced(&mut self, device: &DeviceId) -> Result<(), LibraryError> {
        self.synced.borrow_mut().push(device.clone());
        Ok(())
    }
}

type Script = VecDeque<SyncMessage>;

/// Devices that say what they were given to say.
#[derive(Clone, Default)]
pub struct ScriptedNetwork {
    /// What each device around says.
    pub around: Rc<RefCell<HashMap<DeviceId, Script>>>,
    /// Who calls, and what they say.
    pub caller: Rc<RefCell<Option<(DeviceId, Script)>>>,
    /// The code of the device showing one.
    pub shown: Rc<RefCell<Option<PairingCode>>>,
    pub sent: Rc<RefCell<Vec<SyncMessage>>>,
    /// Whether events sent to them are lost.
    pub deaf: bool,
}

impl ScriptedNetwork {
    pub fn deaf(mut self) -> Self {
        self.deaf = true;
        self
    }

    pub fn around(self, id: &str, says: impl IntoIterator<Item = SyncMessage>) -> Self {
        let says = says.into_iter().collect();
        self.around.borrow_mut().insert(device(id), says);
        self
    }

    pub fn called_by(self, id: &str, says: impl IntoIterator<Item = SyncMessage>) -> Self {
        let says = says.into_iter().collect();
        self.caller.replace(Some((device(id), says)));
        self
    }

    fn channel(&self, says: Script) -> ScriptedChannel {
        ScriptedChannel {
            says,
            sent: Rc::clone(&self.sent),
            deaf: self.deaf,
        }
    }

    fn pairing(&self) -> Result<(ScriptedChannel, SyncKey), SyncError> {
        let (_, says) = self.caller.take().ok_or(SyncError::Unreachable)?;
        Ok((self.channel(says), SyncKey([2; 32])))
    }
}

pub struct ScriptedChannel {
    says: Script,
    sent: Rc<RefCell<Vec<SyncMessage>>>,
    deaf: bool,
}

impl PeerChannel for ScriptedChannel {
    fn send(&mut self, message: &SyncMessage) -> Result<(), SyncError> {
        if self.deaf && matches!(message, SyncMessage::Events(_)) {
            return Err(SyncError::Failed("cut off".into()));
        }
        self.sent.borrow_mut().push(message.clone());
        Ok(())
    }

    fn receive(&mut self) -> Result<SyncMessage, SyncError> {
        let cut = SyncError::Failed("cut off".into());
        self.says.pop_front().ok_or(cut)
    }
}

impl PeerNetwork for ScriptedNetwork {
    type Channel = ScriptedChannel;
    type Incoming = ();

    fn connect(
        &self,
        _own: &DeviceId,
        peer: &PairedDevice,
    ) -> Result<Option<ScriptedChannel>, SyncError> {
        let says = self.around.borrow_mut().remove(&peer.id);
        Ok(says.map(|says| self.channel(says)))
    }

    // The caller is read when let in, and a script is not Send.
    fn wait_for_call(&self) -> Result<(), SyncError> {
        Ok(())
    }

    fn accept(
        &self,
        (): (),
        key_of: &dyn Fn(&DeviceId) -> Option<SyncKey>,
    ) -> Result<(DeviceId, ScriptedChannel), SyncError> {
        let (caller, says) = self.caller.take().ok_or(SyncError::Unreachable)?;
        key_of(&caller).ok_or(SyncError::Refused)?;
        Ok((caller, self.channel(says)))
    }

    fn offer_pairing(&self, code: &PairingCode) -> Result<(ScriptedChannel, SyncKey), SyncError> {
        self.shown.replace(Some(code.clone()));
        self.pairing()
    }

    fn cancel_pairing(&self) {
        self.shown.replace(None);
    }

    fn join_pairing(&self, code: &PairingCode) -> Result<(ScriptedChannel, SyncKey), SyncError> {
        if self.shown.borrow().as_ref() != Some(code) {
            return Err(SyncError::Refused);
        }
        self.pairing()
    }
}
