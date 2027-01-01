use crate::{DeviceId, LibraryError, PairedDevice};

/// Who this device is, and whom it syncs with.
pub trait DeviceRegistry {
    fn own_device(&self) -> Result<DeviceId, LibraryError>;
    fn paired_devices(&self) -> Result<Vec<PairedDevice>, LibraryError>;
    /// Pairing again replaces what was known of the device.
    fn pair_device(&mut self, device: &PairedDevice) -> Result<(), LibraryError>;
    fn forget_device(&mut self, device: &DeviceId) -> Result<(), LibraryError>;
    fn mark_synced(&mut self, device: &DeviceId) -> Result<(), LibraryError>;
}
