use orpheus_domain::{HistoryError, LibraryError};
use thiserror::Error;

use crate::play_queue::PlayQueueError;
use crate::play_track::PlayTrackError;

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("there is no such result")]
    UnknownResult,
    #[error("this track is not in the history")]
    UnknownTrack,
    #[error(transparent)]
    History(#[from] HistoryError),
    #[error(transparent)]
    Library(#[from] LibraryError),
    #[error(transparent)]
    PlayTrack(#[from] PlayTrackError),
    #[error(transparent)]
    PlayQueue(#[from] PlayQueueError),
}
