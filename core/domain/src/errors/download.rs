use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("download failed: {0}")]
pub struct DownloadError(pub String);
