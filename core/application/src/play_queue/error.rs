use orpheus_domain::{CatalogError, QueueError};
use thiserror::Error;

use crate::play_track::PlayTrackError;

#[derive(Debug, Error)]
pub enum PlayQueueError {
    #[error(transparent)]
    Queue(#[from] QueueError),
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error(transparent)]
    Track(#[from] PlayTrackError),
}
