use crate::{AlbumId, CatalogError, SearchResults, Track};

pub trait TrackCatalog {
    fn search(&self, query: &str) -> Result<SearchResults, CatalogError>;

    /// Tracks similar to the seed, the seed possibly included.
    fn radio(&self, seed: &Track) -> Result<Vec<Track>, CatalogError>;

    /// Tracks similar to an album as a whole.
    fn album_radio(&self, album: &AlbumId) -> Result<Vec<Track>, CatalogError>;
}
