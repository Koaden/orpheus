//! What the session puts in the queue, and how it moves through it.

use orpheus_domain::{
    AlbumId, ArtistId, PlayLog, Played, PlaylistId, PlaylistName, Repeat, SearchPick, Track,
    TrackId,
};

use super::{Ports, Session, SessionError};
use crate::play_queue::PlayQueueError;

/// What the queue was started from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// The query of the results.
    Search(String),
    /// Without a name for the liked songs.
    Playlist {
        id: PlaylistId,
        name: Option<PlaylistName>,
    },
    Downloads,
    /// The popular tracks of an artist, by name.
    Artist(String),
    /// The title of an album.
    Album(String),
    /// The artist a mix was made around.
    Mix(String),
}

impl<P: Ports> Session<P> {
    /// Plays one result, which the radio follows.
    pub fn play(&mut self, index: usize) -> Result<(), SessionError> {
        let track = self.result(index)?;
        self.play_queue
            .play(vec![track.clone()], Some(0), self.shuffle)?;
        self.source = Some(self.searched());
        self.log_picked(&SearchPick::Track(track));
        Ok(())
    }

    /// Plays the results as a playlist.
    pub fn play_from(&mut self, index: usize) -> Result<(), SessionError> {
        let results = self.browsing.results().to_vec();
        if index >= results.len() {
            return Err(SessionError::UnknownResult);
        }
        self.play_queue.play(results, Some(index), self.shuffle)?;
        self.source = Some(self.searched());
        Ok(())
    }

    /// Returns whether the track started, which happens when nothing was queued.
    pub fn add(&mut self, index: usize) -> Result<bool, SessionError> {
        let track = self.result(index)?;
        let started = self.play_queue.add(track)?;
        if started {
            self.source = Some(self.searched());
        }
        Ok(started)
    }

    /// Queues a track that is shown somewhere. Returns whether it started.
    pub fn add_track(&mut self, track: &TrackId) -> Result<bool, SessionError> {
        let track = self.shown_track(track)?;
        Ok(self.play_queue.add(track)?)
    }

    /// Plays a track of the history again, which the radio follows.
    pub fn play_recent(&mut self, id: &TrackId) -> Result<(), SessionError> {
        let recent = self.recent_tracks()?;
        let track = recent
            .into_iter()
            .find(|track| track.id() == id)
            .ok_or(SessionError::UnknownTrack)?;
        self.play_queue.play(vec![track], Some(0), self.shuffle)?;
        self.source = None;
        Ok(())
    }

    /// Plays one track of the library, which the radio follows.
    pub fn play_song(&mut self, id: &TrackId) -> Result<(), SessionError> {
        let track = self
            .library_songs()?
            .into_iter()
            .find(|track| track.id() == id)
            .ok_or(SessionError::UnknownTrack)?;
        self.play_queue.play(vec![track], Some(0), self.shuffle)?;
        self.source = None;
        Ok(())
    }

    /// Plays a playlist, shuffled or not as it asks. Without a track chosen, it is
    /// heard from its beginning.
    pub fn play_playlist(
        &mut self,
        playlist: &PlaylistId,
        index: Option<usize>,
    ) -> Result<(), SessionError> {
        let tracks = self.playlists.tracks(playlist)?;
        let listed = self
            .playlists
            .all()?
            .into_iter()
            .find(|listed| listed.id == *playlist);
        let shuffled = listed.as_ref().is_some_and(|listed| listed.shuffled);
        let source = Origin::Playlist {
            id: playlist.clone(),
            name: listed.and_then(|listed| listed.name),
        };
        self.play_list(tracks, index, shuffled, source)?;
        self.log_played(&Played::Playlist(playlist.clone()));
        Ok(())
    }

    /// Applies at once when it is the playlist being heard.
    pub fn set_playlist_shuffle(
        &mut self,
        playlist: &PlaylistId,
        shuffled: bool,
    ) -> Result<(), SessionError> {
        self.playlists.set_shuffle(playlist, shuffled)?;
        if matches!(&self.source, Some(Origin::Playlist { id, .. }) if id == playlist) {
            self.play_queue.set_shuffle(shuffled);
        }
        Ok(())
    }

    pub fn play_artist(&mut self, id: &ArtistId, index: usize) -> Result<(), SessionError> {
        let page = self.open_artist(id).map_err(PlayQueueError::from)?;
        let (tracks, name) = (page.tracks.clone(), page.artist.name.clone());
        self.play_list(tracks, Some(index), self.shuffle, Origin::Artist(name))
    }

    pub fn play_album(&mut self, id: &AlbumId, index: usize) -> Result<(), SessionError> {
        let page = self.open_album(id).map_err(PlayQueueError::from)?;
        let (tracks, album) = (page.tracks.clone(), page.album.clone());
        let source = Origin::Album(album.title.clone());
        self.play_list(tracks, Some(index), self.shuffle, source)?;
        self.log_played(&Played::Album(album));
        Ok(())
    }

    pub fn play_downloads(&mut self, index: usize) -> Result<(), SessionError> {
        let tracks = self.on_device.tracks()?;
        self.play_list(tracks, Some(index), self.shuffle, Origin::Downloads)
    }

    pub fn skip_to_in_queue(&mut self, position: usize) -> Result<(), PlayQueueError> {
        self.play_queue.skip_to(position)
    }

    pub fn remove_from_queue(&mut self, position: usize) -> Result<(), PlayQueueError> {
        self.play_queue.remove(position)
    }

    pub fn move_in_queue(&mut self, from: usize, to: usize) -> Result<(), PlayQueueError> {
        self.play_queue.move_track(from, to)
    }

    pub fn toggle_pause(&mut self) -> Result<(), PlayQueueError> {
        self.play_queue.toggle_pause()
    }

    /// Returns whether another track started.
    pub fn play_next(&mut self) -> Result<bool, PlayQueueError> {
        self.play_queue.next()
    }

    pub fn previous(&mut self) -> Result<(), PlayQueueError> {
        self.play_queue.previous()
    }

    /// To call regularly. Returns whether another track started.
    pub fn advance_if_finished(&mut self) -> Result<bool, PlayQueueError> {
        self.play_queue.advance_if_finished()
    }

    pub fn set_shuffle(&mut self, shuffled: bool) {
        self.shuffle = shuffled;
        self.play_queue.set_shuffle(shuffled);
    }

    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.play_queue.set_repeat(repeat);
    }

    pub(super) fn play_list(
        &mut self,
        tracks: Vec<Track>,
        index: Option<usize>,
        shuffled: bool,
        source: Origin,
    ) -> Result<(), SessionError> {
        if index.unwrap_or(0) >= tracks.len() {
            return Err(SessionError::UnknownTrack);
        }
        self.play_queue.play(tracks, index, shuffled)?;
        self.source = Some(source);
        Ok(())
    }

    /// The music plays all the same when it cannot be kept.
    fn log_played(&mut self, played: &Played) {
        if let Err(error) = self.library.log_played(played) {
            log::warn!("play not kept: {error}");
        }
    }

    fn searched(&self) -> Origin {
        Origin::Search(self.browsing.query().to_owned())
    }

    fn result(&self, index: usize) -> Result<Track, SessionError> {
        self.browsing
            .results()
            .get(index)
            .cloned()
            .ok_or(SessionError::UnknownResult)
    }
}
