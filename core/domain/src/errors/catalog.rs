use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("catalog unavailable: {0}")]
pub struct CatalogError(pub String);
