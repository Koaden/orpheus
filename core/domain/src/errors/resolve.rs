use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("cannot get an audio stream: {0}")]
pub struct ResolveError(pub String);
