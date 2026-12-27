use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("audio player failed: {0}")]
pub struct PlayerError(pub String);
