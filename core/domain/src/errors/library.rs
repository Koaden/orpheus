use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("library failed: {0}")]
pub struct LibraryError(pub String);
