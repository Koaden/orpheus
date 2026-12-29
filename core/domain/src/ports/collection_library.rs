use crate::errors::LibraryError;
use crate::models::{Album, AlbumId, Artist, ArtistId};

/// The artists followed and the albums saved.
pub trait CollectionLibrary {
    /// Most recent first.
    fn followed_artists(&self) -> Result<Vec<Artist>, LibraryError>;
    fn follow_artist(&mut self, artist: &Artist) -> Result<(), LibraryError>;
    fn unfollow_artist(&mut self, artist: &ArtistId) -> Result<(), LibraryError>;
    /// Most recent first.
    fn saved_albums(&self) -> Result<Vec<Album>, LibraryError>;
    fn save_album(&mut self, album: &Album) -> Result<(), LibraryError>;
    fn remove_album(&mut self, album: &AlbumId) -> Result<(), LibraryError>;
}
