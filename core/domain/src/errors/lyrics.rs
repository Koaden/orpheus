use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("lyrics lookup failed: {0}")]
pub struct LyricsError(pub String);
