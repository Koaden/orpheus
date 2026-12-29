use orpheus_domain::HistoryError;
use thiserror::Error;

use crate::play_queue::PlayQueueError;

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("there is no such result")]
    UnknownResult,
    #[error("this track is not in the history")]
    UnknownTrack,
    #[error(transparent)]
    History(#[from] HistoryError),
    #[error(transparent)]
    PlayQueue(#[from] PlayQueueError),
}
