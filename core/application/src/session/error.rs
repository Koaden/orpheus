use thiserror::Error;

use crate::play_queue::PlayQueueError;

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("there is no such result")]
    UnknownResult,
    #[error(transparent)]
    PlayQueue(#[from] PlayQueueError),
}
