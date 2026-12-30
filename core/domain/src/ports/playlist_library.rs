use crate::{LibraryError, Playlist, PlaylistId, PlaylistName, Track, TrackId};

/// The playlists, kept between launches.
pub trait PlaylistLibrary {
    /// The liked songs first, then the others, oldest first.
    fn playlists(&self) -> Result<Vec<Playlist>, LibraryError>;
    /// In the order they were added.
    fn playlist_tracks(&self, playlist: &PlaylistId) -> Result<Vec<Track>, LibraryError>;
    fn create_playlist(&mut self, name: &PlaylistName) -> Result<PlaylistId, LibraryError>;
    fn delete_playlist(&mut self, playlist: &PlaylistId) -> Result<(), LibraryError>;
    /// Does nothing for a track already there, or a playlist that is gone.
    fn add_to_playlist(&mut self, playlist: &PlaylistId, track: &Track)
    -> Result<(), LibraryError>;
    fn remove_from_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
    ) -> Result<(), LibraryError>;
}
