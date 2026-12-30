use crate::errors::CatalogError;
use crate::models::{AlbumId, AlbumPage, ArtistId, ArtistPage};

pub trait Discography {
    fn artist(&self, id: &ArtistId) -> Result<ArtistPage, CatalogError>;
    fn album(&self, id: &AlbumId) -> Result<AlbumPage, CatalogError>;
}
