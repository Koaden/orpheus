use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CatalogError {
    #[error("catalog unavailable: {0}")]
    Unavailable(String),
    /// Some channels have no page of an artist.
    #[error("there is no artist page for this channel")]
    NoArtistPage,
}
