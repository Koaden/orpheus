//! What was picked from searches, offered again before the next one.

use orpheus_domain::{AlbumId, ArtistId, LibraryError, SearchLog, SearchPick, Track, TrackId};

use super::{Ports, Session, SessionError};

const RECENT_SEARCHES: usize = 8;

impl<P: Ports> Session<P> {
    /// Most recent first.
    pub fn recent_searches(&self) -> Result<Vec<SearchPick>, LibraryError> {
        let mut picked = self.library.picked()?;
        picked.truncate(RECENT_SEARCHES);
        Ok(picked)
    }

    /// Plays a track picked before, which the radio follows.
    pub fn play_picked(&mut self, id: &TrackId) -> Result<(), SessionError> {
        let track = self
            .picked_tracks()?
            .into_iter()
            .find(|track| track.id() == id)
            .ok_or(SessionError::UnknownTrack)?;
        self.play_queue
            .play(vec![track.clone()], Some(0), self.shuffle)?;
        self.source = None;
        self.log_picked(&SearchPick::Track(track));
        Ok(())
    }

    /// To call when an artist is opened from the results, or from what was picked.
    pub fn pick_artist(&mut self, id: &ArtistId) -> Result<(), SessionError> {
        let found = self
            .browsing
            .found_artists()
            .iter()
            .find(|artist| artist.id == *id);
        let artist = match found {
            Some(artist) => artist.clone(),
            None => self
                .recent_searches()?
                .into_iter()
                .find_map(|pick| match pick {
                    SearchPick::Artist(artist) if artist.id == *id => Some(artist),
                    _ => None,
                })
                .ok_or(SessionError::UnknownResult)?,
        };
        self.log_picked(&SearchPick::Artist(artist));
        Ok(())
    }

    /// As [`Self::pick_artist`], for an album.
    pub fn pick_album(&mut self, id: &AlbumId) -> Result<(), SessionError> {
        let found = self
            .browsing
            .found_albums()
            .iter()
            .find(|album| album.id == *id);
        let album = match found {
            Some(album) => album.clone(),
            None => self
                .recent_searches()?
                .into_iter()
                .find_map(|pick| match pick {
                    SearchPick::Album(album) if album.id == *id => Some(album),
                    _ => None,
                })
                .ok_or(SessionError::UnknownResult)?,
        };
        self.log_picked(&SearchPick::Album(album));
        Ok(())
    }

    pub(super) fn picked_tracks(&self) -> Result<Vec<Track>, LibraryError> {
        let picked = self.recent_searches()?.into_iter();
        Ok(picked
            .filter_map(|pick| match pick {
                SearchPick::Track(track) => Some(track),
                _ => None,
            })
            .collect())
    }

    /// The pick is opened all the same when it cannot be kept.
    pub(super) fn log_picked(&mut self, pick: &SearchPick) {
        if let Err(error) = self.library.log_picked(pick) {
            log::warn!("search pick not kept: {error}");
        }
    }
}
