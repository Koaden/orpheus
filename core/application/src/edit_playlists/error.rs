use orpheus_domain::{LibraryError, PlaylistError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EditPlaylistsError {
    #[error(transparent)]
    Playlist(#[from] PlaylistError),
    #[error(transparent)]
    Library(#[from] LibraryError),
}
