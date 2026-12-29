use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("listening history failed: {0}")]
pub struct HistoryError(pub String);
