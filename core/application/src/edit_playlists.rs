use std::collections::HashSet;

use orpheus_domain::{
    LibraryError, Playlist, PlaylistError, PlaylistId, PlaylistLibrary, PlaylistName,
    PlaylistPicture, Track, TrackId,
};

pub use error::EditPlaylistsError;

mod error;

/// What a listener does with playlists, the liked songs being one of them.
pub struct EditPlaylists<L> {
    library: L,
}

impl<L: PlaylistLibrary> EditPlaylists<L> {
    pub fn new(library: L) -> Self {
        Self { library }
    }

    pub fn all(&self) -> Result<Vec<Playlist>, LibraryError> {
        self.library.playlists()
    }

    pub fn tracks(&self, playlist: &PlaylistId) -> Result<Vec<Track>, LibraryError> {
        self.library.playlist_tracks(playlist)
    }

    pub fn create(&mut self, name: &str) -> Result<PlaylistId, EditPlaylistsError> {
        let name = PlaylistName::new(name)?;
        Ok(self.library.create_playlist(&name)?)
    }

    pub fn delete(&mut self, playlist: &PlaylistId) -> Result<(), EditPlaylistsError> {
        if playlist.is_liked() {
            return Err(PlaylistError::LikedSongsStay.into());
        }
        Ok(self.library.delete_playlist(playlist)?)
    }

    /// Without a picture, the covers of the tracks show again.
    pub fn set_picture(
        &mut self,
        playlist: &PlaylistId,
        picture: Option<&str>,
    ) -> Result<(), EditPlaylistsError> {
        if playlist.is_liked() {
            return Err(PlaylistError::LikedSongsKeepTheirHeart.into());
        }
        let picture = picture.map(PlaylistPicture::new).transpose()?;
        Ok(self
            .library
            .set_playlist_picture(playlist, picture.as_ref())?)
    }

    pub fn add(&mut self, playlist: &PlaylistId, track: &Track) -> Result<(), LibraryError> {
        self.library.add_to_playlist(playlist, track)
    }

    pub fn remove(&mut self, playlist: &PlaylistId, track: &TrackId) -> Result<(), LibraryError> {
        self.library.remove_from_playlist(playlist, track)
    }

    /// The tracks kept in at least one playlist.
    pub fn saved(&self) -> Result<HashSet<TrackId>, LibraryError> {
        let mut saved = HashSet::new();
        for playlist in self.all()? {
            saved.extend(self.tracks(&playlist.id)?.into_iter().map(|track| track.id));
        }
        Ok(saved)
    }
}
