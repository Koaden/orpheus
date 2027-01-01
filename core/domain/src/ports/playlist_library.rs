use crate::{
    LibraryError, MixLink, Playlist, PlaylistId, PlaylistName, PlaylistPicture, Track, TrackId,
};

/// The playlists, kept between launches.
pub trait PlaylistLibrary {
    /// The liked songs first, then the others, oldest first.
    fn playlists(&self) -> Result<Vec<Playlist>, LibraryError>;
    /// In the order they were added, unless moved since.
    fn playlist_tracks(&self, playlist: &PlaylistId) -> Result<Vec<Track>, LibraryError>;
    fn create_playlist(&mut self, name: &PlaylistName) -> Result<PlaylistId, LibraryError>;
    fn delete_playlist(&mut self, playlist: &PlaylistId) -> Result<(), LibraryError>;
    /// Does nothing for a playlist that is gone.
    fn rename_playlist(
        &mut self,
        playlist: &PlaylistId,
        name: &PlaylistName,
    ) -> Result<(), LibraryError>;
    /// Kept for the liked songs too. Does nothing for a playlist that is gone.
    fn set_playlist_shuffle(
        &mut self,
        playlist: &PlaylistId,
        shuffled: bool,
    ) -> Result<(), LibraryError>;
    /// Puts a track at another place, the last one when there are fewer.
    fn move_in_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
        to: usize,
    ) -> Result<(), LibraryError>;
    /// None goes back to the covers of the tracks. Does nothing for a playlist that is gone.
    fn set_playlist_picture(
        &mut self,
        playlist: &PlaylistId,
        picture: Option<&PlaylistPicture>,
    ) -> Result<(), LibraryError>;
    /// Ties a playlist to the mix it was kept from. Does nothing for a playlist that is
    /// gone.
    fn set_playlist_mix(
        &mut self,
        playlist: &PlaylistId,
        mix: &MixLink,
    ) -> Result<(), LibraryError>;
    /// Does nothing for a track already there, or a playlist that is gone.
    fn add_to_playlist(&mut self, playlist: &PlaylistId, track: &Track)
    -> Result<(), LibraryError>;
    fn remove_from_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
    ) -> Result<(), LibraryError>;
}
