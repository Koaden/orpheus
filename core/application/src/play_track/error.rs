use orpheus_domain::{PlayerError, ResolveError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PlayTrackError {
    #[error("this track is not on this device")]
    Offline,
    #[error(transparent)]
    Resolve(#[from] ResolveError),
    #[error(transparent)]
    Player(#[from] PlayerError),
}
