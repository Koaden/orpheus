use orpheus_domain::{
    AudioPlayer, CatalogError, EndOfQueue, Queue, Randomness, StreamResolver, Track, TrackCatalog,
};

use crate::play_queue::{PlayQueue, PlayQueueError};
use crate::play_track::PlayTrack;
use crate::search_tracks::SearchTracks;

pub use error::SessionError;

mod error;

/// What a listener does in any interface: it keeps the results of the last search and
/// ties the use cases together.
pub struct Session<C, R, P, N> {
    pub play_track: PlayTrack<R, P>,
    play_queue: PlayQueue<C, N>,
    search_tracks: SearchTracks<C>,
    /// The last search, which results are picked from by position.
    results: Vec<Track>,
    /// What the results answer.
    query: String,
    /// The query of the results the queue was started from.
    source: Option<String>,
}

impl<C, R, P, N> Session<C, R, P, N>
where
    C: TrackCatalog + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
    N: Randomness,
{
    pub fn new(catalog: C, resolver: R, player: P, randomness: N) -> Self {
        Self {
            play_track: PlayTrack::new(resolver, player),
            play_queue: PlayQueue::new(catalog.clone(), randomness),
            search_tracks: SearchTracks::new(catalog),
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

    /// Plays one result, followed by what the end of queue setting says.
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

    pub fn set_repeat_one(&mut self, repeat_one: bool) {
        self.play_queue.set_repeat_one(repeat_one, &self.play_track);
    }

    pub fn set_end_of_queue(&mut self, end_of_queue: EndOfQueue) {
        self.play_queue
            .set_end_of_queue(end_of_queue, &self.play_track);
    }

    fn result(&self, index: usize) -> Result<Track, SessionError> {
        self.results
            .get(index)
            .cloned()
            .ok_or(SessionError::UnknownResult)
    }
}
