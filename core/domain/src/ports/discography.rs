use crate::errors::CatalogError;
use crate::models::{AlbumId, AlbumPage, ArtistId, ArtistPage};

pub trait Discography {
    fn artist(&self, id: &ArtistId) -> Result<ArtistPage, CatalogError>;
    /// Not every channel a track comes from has the page of an artist.
    fn has_artist_page(&self, id: &ArtistId) -> Result<bool, CatalogError>;
    fn album(&self, id: &AlbumId) -> Result<AlbumPage, CatalogError>;
}
