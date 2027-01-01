use crate::{DeviceId, PairedDevice, PairingCode, SyncError, SyncKey, SyncMessage};

/// An encrypted link to another device.
pub trait PeerChannel {
    fn send(&mut self, message: &SyncMessage) -> Result<(), SyncError>;
    fn receive(&mut self) -> Result<SyncMessage, SyncError>;
}

/// The devices around, on the local network.
pub trait PeerNetwork {
    type Channel: PeerChannel;
    /// A caller not yet known to be a paired device.
    type Incoming: Send;

    /// None when the device is not around.
    fn connect(
        &self,
        own: &DeviceId,
        peer: &PairedDevice,
    ) -> Result<Option<Self::Channel>, SyncError>;

    /// Waits for anyone to connect.
    fn wait_for_call(&self) -> Result<Self::Incoming, SyncError>;

    /// Lets the caller in if it is a paired device, `key_of` telling which are.
    fn accept(
        &self,
        incoming: Self::Incoming,
        key_of: &dyn Fn(&DeviceId) -> Option<SyncKey>,
    ) -> Result<(DeviceId, Self::Channel), SyncError>;

    /// Waits a while for a device given the same code. One attempt only.
    fn offer_pairing(&self, code: &PairingCode) -> Result<(Self::Channel, SyncKey), SyncError>;

    /// Closes the window opened by [`Self::offer_pairing`]: its code pairs no more.
    fn cancel_pairing(&self);

    /// Finds the device showing the code.
    fn join_pairing(&self, code: &PairingCode) -> Result<(Self::Channel, SyncKey), SyncError>;
}
