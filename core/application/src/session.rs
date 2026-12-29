use orpheus_domain::{
    AudioPlayer, CatalogError, HistoryError, ListeningHistory, Queue, Randomness, Repeat,
    StreamResolver, Track, TrackCatalog, Volume, VolumeControl, VolumeMemory,
};

use crate::log_listens::LogListens;
use crate::play_queue::{PlayQueue, PlayQueueError};
use crate::play_track::PlayTrack;
use crate::search_tracks::SearchTracks;

pub use error::SessionError;

mod error;

/// What a listener does in any interface: it keeps the results of the last search and
/// ties the use cases together.
pub struct Session<C, R, P, N, L> {
    pub play_track: PlayTrack<R, P>,
    play_queue: PlayQueue<C, N>,
    search_tracks: SearchTracks<C>,
    log_listens: LogListens<L>,
    /// What is kept between launches.
    library: L,
    /// The last search, which results are picked from by position.
    results: Vec<Track>,
    /// What the results answer.
    query: String,
    /// The query of the results the queue was started from.
    source: Option<String>,
}

impl<C, R, P, N, L> Session<C, R, P, N, L>
where
    C: TrackCatalog + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
    N: Randomness,
    L: ListeningHistory + Clone,
{
    pub fn new(catalog: C, resolver: R, player: P, randomness: N, library: L) -> Self {
        Self {
            play_track: PlayTrack::new(resolver, player),
            play_queue: PlayQueue::new(catalog.clone(), randomness),
            search_tracks: SearchTracks::new(catalog),
            log_listens: LogListens::new(library.clone()),
            library,
            results: Vec::new(),
            query: String::new(),
            source: None,
        }
    }

    pub fn results(&self) -> &[Track] {
        &self.results
    }

    /// The search the queue was started from, which later searches leave as it is.
    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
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
        self.source = Some(self.query.clone());
        Ok(())
    }

    /// Plays the results as a playlist.
    pub fn play_from(&mut self, index: usize) -> Result<(), SessionError> {
        if index >= self.results.len() {
            return Err(SessionError::UnknownResult);
        }
        let results = self.results.clone();
        self.play_queue.play(results, index, &mut self.play_track)?;
        self.source = Some(self.query.clone());
        Ok(())
    }

    /// Returns whether the track started, which happens when nothing was queued.
    pub fn add(&mut self, index: usize) -> Result<bool, SessionError> {
        let track = self.result(index)?;
        let started = self.play_queue.add(track, &mut self.play_track)?;
        if started {
            self.source = Some(self.query.clone());
        }
        Ok(started)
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
