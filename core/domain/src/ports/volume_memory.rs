use crate::{LibraryError, Volume};

/// The volume chosen on this device, kept between launches.
pub trait VolumeMemory {
    /// None until one was chosen.
    fn remembered_volume(&self) -> Result<Option<Volume>, LibraryError>;
    fn remember_volume(&mut self, volume: Volume) -> Result<(), LibraryError>;
}
