use orpheus_domain::{LibraryError, SyncError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SyncDevicesError {
    #[error(transparent)]
    Sync(#[from] SyncError),
    #[error(transparent)]
    Library(#[from] LibraryError),
}
