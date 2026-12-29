use orpheus_domain::{DownloadError, LibraryError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DownloadTracksError {
    #[error(transparent)]
    Download(#[from] DownloadError),
    #[error(transparent)]
    Library(#[from] LibraryError),
}
