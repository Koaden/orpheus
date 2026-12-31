use crate::{CatalogError, GenrePlaylist, Track};

/// The playlists a catalog makes for each genre.
pub trait GenreGuide {
    /// Those in which some of these artists are, each with the ones found.
    fn genre_playlists(&self, artists: &[String]) -> Result<Vec<GenrePlaylist>, CatalogError>;

    fn genre_tracks(&self, playlist: &str) -> Result<Vec<Track>, CatalogError>;
}
