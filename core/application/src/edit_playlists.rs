use std::collections::HashSet;

use orpheus_domain::{
    LibraryError, MixLink, Playlist, PlaylistId, PlaylistLibrary, PlaylistName, PlaylistPicture,
    Track, TrackId, is_on_device,
};

pub use error::EditPlaylistsError;

mod error;

/// A playlist, with what only its tracks tell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedPlaylist {
    pub playlist: Playlist,
    /// Whether the track asked about is in it.
    pub holds: bool,
    /// Whether every track of it is on the device.
    pub downloaded: bool,
}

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

    /// Every playlist, told apart by the track asked about and by what is on the device.
    pub fn listed(
        &self,
        asked: Option<&TrackId>,
        on_device: &HashSet<TrackId>,
    ) -> Result<Vec<ListedPlaylist>, LibraryError> {
        self.all()?
            .into_iter()
            .map(|playlist| {
                let tracks = self.tracks(&playlist.id)?;
                Ok(ListedPlaylist {
                    holds: tracks.iter().any(|track| Some(track.id()) == asked),
                    downloaded: is_on_device(&tracks, |id| on_device.contains(id)),
                    playlist,
                })
            })
            .collect()
    }

    pub fn tracks(&self, playlist: &PlaylistId) -> Result<Vec<Track>, LibraryError> {
        self.library.playlist_tracks(playlist)
    }

    pub fn create(&mut self, name: &str) -> Result<PlaylistId, EditPlaylistsError> {
        let name = PlaylistName::new(name)?;
        Ok(self.library.create_playlist(&name)?)
    }

    pub fn delete(&mut self, playlist: &PlaylistId) -> Result<(), EditPlaylistsError> {
        playlist.ensure_deletable()?;
        Ok(self.library.delete_playlist(playlist)?)
    }

    pub fn rename(&mut self, playlist: &PlaylistId, name: &str) -> Result<(), EditPlaylistsError> {
        playlist.ensure_renamable()?;
        let name = PlaylistName::new(name)?;
        Ok(self.library.rename_playlist(playlist, &name)?)
    }

    pub fn set_shuffle(
        &mut self,
        playlist: &PlaylistId,
        shuffled: bool,
    ) -> Result<(), LibraryError> {
        self.library.set_playlist_shuffle(playlist, shuffled)
    }

    pub fn move_track(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
        to: usize,
    ) -> Result<(), LibraryError> {
        self.library.move_in_playlist(playlist, track, to)
    }

    /// Without a picture, the covers of the tracks show again.
    pub fn set_picture(
        &mut self,
        playlist: &PlaylistId,
        picture: Option<&str>,
    ) -> Result<(), EditPlaylistsError> {
        playlist.ensure_picturable()?;
        let picture = picture.map(PlaylistPicture::new).transpose()?;
        Ok(self
            .library
            .set_playlist_picture(playlist, picture.as_ref())?)
    }

    pub fn tie_to_mix(&mut self, playlist: &PlaylistId, mix: &MixLink) -> Result<(), LibraryError> {
        self.library.set_playlist_mix(playlist, mix)
    }

    pub fn add(&mut self, playlist: &PlaylistId, track: &Track) -> Result<(), LibraryError> {
        self.library.add_to_playlist(playlist, track)
    }

    pub fn remove(&mut self, playlist: &PlaylistId, track: &TrackId) -> Result<(), LibraryError> {
        self.library.remove_from_playlist(playlist, track)
    }

    /// The tracks in the liked songs.
    pub fn liked(&self) -> Result<HashSet<TrackId>, LibraryError> {
        Ok(self
            .tracks(&PlaylistId::liked())?
            .into_iter()
            .map(|track| track.id().clone())
            .collect())
    }
}
