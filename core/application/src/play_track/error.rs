use orpheus_domain::{PlayerError, ResolveError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PlayTrackError {
    #[error(transparent)]
    Resolve(#[from] ResolveError),
    #[error(transparent)]
    Player(#[from] PlayerError),
}
