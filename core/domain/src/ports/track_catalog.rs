use crate::{CatalogError, Track};

pub trait TrackCatalog {
    fn search(&self, query: &str) -> Result<Vec<Track>, CatalogError>;

    /// Tracks similar to the seed, the seed possibly included.
    fn radio(&self, seed: &Track) -> Result<Vec<Track>, CatalogError>;
}
