use orpheus_domain::{
    AudioPlayer, CatalogError, DownloadLibrary, HistoryError, LibraryError, ListeningHistory,
    PlaylistId, PlaylistLibrary, PlaylistName, Queue, Randomness, Repeat, StreamResolver, Track,
    TrackCatalog, TrackId, Volume, VolumeControl, VolumeMemory,
};

use crate::edit_playlists::EditPlaylists;
use crate::log_listens::LogListens;
use crate::play_queue::{PlayQueue, PlayQueueError};
use crate::play_track::PlayTrack;
use crate::search_tracks::SearchTracks;

pub use error::SessionError;

mod error;

/// What the queue was started from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// The query of the results.
    Search(String),
    /// None for the liked songs.
    Playlist(Option<PlaylistName>),
    Downloads,
}

/// What a listener does in any interface: it keeps the results of the last search and
/// ties the use cases together.
pub struct Session<C, R, P, N, L> {
    pub play_track: PlayTrack<R, P>,
    pub playlists: EditPlaylists<L>,
    play_queue: PlayQueue<C, N>,
    search_tracks: SearchTracks<C>,
    log_listens: LogListens<L>,
    /// What is kept between launches.
    library: L,
    /// The last search, which results are picked from by position.
    results: Vec<Track>,
    /// What the results answer.
    query: String,
    source: Option<Origin>,
    /// The tracks of the list last opened, which can be picked from too.
    opened: Vec<Track>,
}

impl<C, R, P, N, L> Session<C, R, P, N, L>
where
    C: TrackCatalog + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
    N: Randomness,
    L: ListeningHistory + PlaylistLibrary + DownloadLibrary + Clone,
{
    pub fn new(catalog: C, resolver: R, player: P, randomness: N, library: L) -> Self {
        Self {
            play_track: PlayTrack::new(resolver, player),
            playlists: EditPlaylists::new(library.clone()),
            play_queue: PlayQueue::new(catalog.clone(), randomness),
            search_tracks: SearchTracks::new(catalog),
            log_listens: LogListens::new(library.clone()),
            library,
            results: Vec::new(),
            query: String::new(),
            source: None,
            opened: Vec::new(),
        }
    }

    pub fn results(&self) -> &[Track] {
        &self.results
    }

    /// Later searches leave it as it is.
    pub fn source(&self) -> Option<&Origin> {
        self.source.as_ref()
    }

    pub fn queue(&self) -> &Queue {
        self.play_queue.queue()
    }

    pub fn search(&mut self, query: &str) -> Result<(), CatalogError> {
        self.results = self.search_tracks.run(query)?;
        query.clone_into(&mut self.query);
        self.play_track.preload(&self.results);
        Ok(())
    }

    /// Plays one result, which the radio follows.
    pub fn play(&mut self, index: usize) -> Result<(), SessionError> {
        let track = self.result(index)?;
        self.play_queue.play(vec![track], 0, &mut self.play_track)?;
        self.source = Some(self.searched());
        Ok(())
    }

    /// Plays the results as a playlist.
    pub fn play_from(&mut self, index: usize) -> Result<(), SessionError> {
        if index >= self.results.len() {
            return Err(SessionError::UnknownResult);
        }
        let results = self.results.clone();
        self.play_queue.play(results, index, &mut self.play_track)?;
        self.source = Some(self.searched());
        Ok(())
    }

    /// Returns whether the track started, which happens when nothing was queued.
    pub fn add(&mut self, index: usize) -> Result<bool, SessionError> {
        let track = self.result(index)?;
        let started = self.play_queue.add(track, &mut self.play_track)?;
        if started {
            self.source = Some(self.searched());
        }
        Ok(started)
    }

    /// Queues a track that is shown somewhere. Returns whether it started.
    pub fn add_track(&mut self, track_id: &str) -> Result<bool, SessionError> {
        let track = self.shown_track(track_id)?;
        Ok(self.play_queue.add(track, &mut self.play_track)?)
    }

    /// The tracks of a playlist, to show them.
    pub fn open_playlist(&mut self, playlist: &PlaylistId) -> Result<&[Track], SessionError> {
        self.opened = self.playlists.tracks(playlist)?;
        Ok(&self.opened)
    }

    pub fn play_playlist(
        &mut self,
        playlist: &PlaylistId,
        index: usize,
    ) -> Result<(), SessionError> {
        let tracks = self.playlists.tracks(playlist)?;
        if index >= tracks.len() {
            return Err(SessionError::UnknownTrack);
        }
        let name = self
            .playlists
            .all()?
            .into_iter()
            .find(|listed| listed.id == *playlist)
            .and_then(|listed| listed.name);
        self.play_queue.play(tracks, index, &mut self.play_track)?;
        self.source = Some(Origin::Playlist(name));
        Ok(())
    }

    /// The downloaded tracks, most recent first.
    pub fn downloads(&self) -> Result<Vec<Track>, LibraryError> {
        self.library.downloads()
    }

    pub fn play_downloads(&mut self, index: usize) -> Result<(), SessionError> {
        let tracks = self.library.downloads()?;
        if index >= tracks.len() {
            return Err(SessionError::UnknownTrack);
        }
        self.play_queue.play(tracks, index, &mut self.play_track)?;
        self.source = Some(Origin::Downloads);
        Ok(())
    }

    /// To call once a track was downloaded or removed: it is played from elsewhere.
    pub fn forget_stream(&self, track: &TrackId) {
        self.play_track.forget_stream(track);
    }

    pub fn add_to_playlist(
        &mut self,
        playlist: &PlaylistId,
        track_id: &str,
    ) -> Result<(), SessionError> {
        let track = self.shown_track(track_id)?;
        Ok(self.playlists.add(playlist, &track)?)
    }

    pub fn remove_from_playlist(
        &mut self,
        playlist: &PlaylistId,
        track_id: &str,
    ) -> Result<(), SessionError> {
        let track = self.shown_track(track_id)?;
        Ok(self.playlists.remove(playlist, &track.id)?)
    }

    /// What the quick add button does.
    pub fn like(&mut self, track_id: &str) -> Result<(), SessionError> {
        self.add_to_playlist(&PlaylistId::liked(), track_id)
    }

    /// A track shown somewhere: in a list, the results, the queue or the history.
    pub fn shown_track(&self, track_id: &str) -> Result<Track, SessionError> {
        let is_it = |track: &&Track| track.id.to_string() == track_id;
        let shown = self
            .opened
            .iter()
            .chain(&self.results)
            .chain(self.queue().tracks())
            .chain(self.play_track.current())
            .find(is_it);
        if let Some(track) = shown {
            return Ok(track.clone());
        }
        let liked = self.playlists.tracks(&PlaylistId::liked())?;
        let downloads = self.downloads()?;
        self.recent_tracks()?
            .iter()
            .chain(&liked)
            .chain(&downloads)
            .find(is_it)
            .cloned()
            .ok_or(SessionError::UnknownTrack)
    }

    /// Returns whether another track started.
    pub fn play_next(&mut self) -> Result<bool, PlayQueueError> {
        self.play_queue.next(&mut self.play_track)
    }

    pub fn previous(&mut self) -> Result<(), PlayQueueError> {
        self.play_queue.previous(&mut self.play_track)
    }

    /// To call regularly. Returns whether another track started.
    pub fn advance_if_finished(&mut self) -> Result<bool, PlayQueueError> {
        self.play_queue.advance_if_finished(&mut self.play_track)
    }

    pub fn set_shuffle(&mut self, shuffled: bool) {
        self.play_queue.set_shuffle(shuffled, &self.play_track);
    }

    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.play_queue.set_repeat(repeat, &self.play_track);
    }

    /// To call regularly, so that what is heard gets into the history. Returns whether
    /// the recent tracks changed.
    pub fn log_listen(&mut self) -> Result<bool, HistoryError> {
        let position = self.play_track.position();
        self.log_listens
            .observe(self.play_track.current_play(), position)
    }

    /// Stops for good, recording what was being heard.
    pub fn close(&mut self) -> Result<(), HistoryError> {
        let logged = self.log_listen();
        self.play_track.stop();
        logged?;
        self.log_listens.finish().map(drop)
    }

    pub fn recent_tracks(&self) -> Result<Vec<Track>, HistoryError> {
        self.log_listens.recent_tracks()
    }

    /// Plays a track of the history again, which the radio follows.
    pub fn play_recent(&mut self, track_id: &str) -> Result<(), SessionError> {
        let recent = self.recent_tracks()?;
        let track = recent
            .into_iter()
            .find(|track| track.id.to_string() == track_id)
            .ok_or(SessionError::UnknownTrack)?;
        self.play_queue.play(vec![track], 0, &mut self.play_track)?;
        self.source = None;
        Ok(())
    }

    fn searched(&self) -> Origin {
        Origin::Search(self.query.clone())
    }

    fn result(&self, index: usize) -> Result<Track, SessionError> {
        self.results
            .get(index)
            .cloned()
            .ok_or(SessionError::UnknownResult)
    }
}

/// Where the player has a volume of its own.
impl<C, R, P: VolumeControl, N, L: VolumeMemory> Session<C, R, P, N, L>
where
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
{
    /// To call once at launch.
    pub fn restore_volume(&mut self) -> Result<(), SessionError> {
        if let Some(volume) = self.library.remembered_volume()? {
            self.play_track.set_volume(volume)?;
        }
        Ok(())
    }

    pub fn set_volume(&mut self, volume: Volume) -> Result<(), SessionError> {
        self.play_track.set_volume(volume)?;
        Ok(self.library.remember_volume(volume)?)
    }
}
