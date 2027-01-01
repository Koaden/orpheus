use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SyncError {
    #[error("no device answered")]
    Unreachable,
    #[error("the other device refused the code or the key")]
    Refused,
    #[error("the other device runs another version of the app")]
    Incompatible,
    #[error("sync failed: {0}")]
    Failed(String),
}
