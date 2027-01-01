use crate::{Event, LibraryError, Merged, VersionVector};

/// Every change ever made to the library, on this device or another.
pub trait EventLog {
    fn known(&self) -> Result<VersionVector, LibraryError>;

    fn events_beyond(&self, known: &VersionVector) -> Result<Vec<Event>, LibraryError>;

    /// Adds the events not held yet and brings the library up to date, all or nothing.
    fn merge(&mut self, events: &[Event]) -> Result<Merged, LibraryError>;
}
