use std::time::Duration;

use orpheus_domain::{
    AudioPlayer, EndOfQueue, PlayQueue, Randomness, StreamResolver, Track, TrackCatalog, Volume,
    VolumeControl,
};
use thiserror::Error;

use crate::playback::{Playback, PlaybackError};
use crate::search_tracks::SearchTracks;

#[derive(Debug, Error)]
pub enum ListeningError {
    #[error("there is no such result")]
    UnknownResult,
    #[error(transparent)]
    Playback(#[from] PlaybackError),
}

/// What a listener does in any interface: search, then pick among the results.
pub struct Listening<C, R, P, N> {
    search: SearchTracks<C>,
    playback: Playback<C, R, P, N>,
    /// The last search, which results are picked from by position.
    results: Vec<Track>,
}

impl<C, R, P, N> Listening<C, R, P, N>
where
    C: TrackCatalog + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
    N: Randomness,
{
    pub fn new(catalog: C, resolver: R, player: P, randomness: N) -> Self {
        Self {
            search: SearchTracks::new(catalog.clone()),
            playback: Playback::new(catalog, resolver, player, randomness),
            results: Vec::new(),
        }
    }

    pub fn results(&self) -> &[Track] {
        &self.results
    }

    pub fn queue(&self) -> &PlayQueue {
        self.playback.queue()
    }

    pub fn now_playing(&self) -> Option<&Track> {
        self.playback.now_playing()
    }

    pub fn search(&mut self, query: &str) -> Result<(), PlaybackError> {
        self.results = self.search.run(query)?;
        self.playback.preload(&self.results);
        Ok(())
    }

    /// Plays one result, followed by what the end of queue setting says.
    pub fn play(&mut self, index: usize) -> Result<(), ListeningError> {
        let track = self.result(index)?;
        self.playback.play(vec![track], 0)?;
        self.playback.prepare_next();
        Ok(())
    }

    /// Plays the results as a playlist.
    pub fn play_from(&mut self, index: usize) -> Result<(), ListeningError> {
        if index >= self.results.len() {
            return Err(ListeningError::UnknownResult);
        }
        self.playback.play(self.results.clone(), index)?;
        self.playback.prepare_next();
        Ok(())
    }

    /// Returns whether the track started, which happens when nothing was queued.
    pub fn add(&mut self, index: usize) -> Result<bool, ListeningError> {
        let track = self.result(index)?;
        let started = self.playback.add(track)?;
        if started {
            self.playback.prepare_next();
        }
        Ok(started)
    }

    /// Returns whether another track started.
    pub fn play_next(&mut self) -> Result<bool, PlaybackError> {
        let started = self.playback.play_next()?;
        if started {
            self.playback.prepare_next();
        }
        Ok(started)
    }

    pub fn previous(&mut self) -> Result<(), PlaybackError> {
        self.playback.play_previous()?;
        self.playback.prepare_next();
        Ok(())
    }

    /// To call regularly. Returns whether another track started.
    pub fn advance_if_finished(&mut self) -> Result<bool, PlaybackError> {
        let started = self.playback.advance_if_finished()?;
        if started {
            self.playback.prepare_next();
        }
        Ok(started)
    }

    pub fn toggle_pause(&mut self) -> Result<(), PlaybackError> {
        self.playback.toggle_pause()
    }

    pub fn position(&mut self) -> Option<Duration> {
        self.playback.position()
    }

    pub fn seek(&mut self, track_id: &str, position: Duration) -> Result<(), PlaybackError> {
        self.playback.seek(track_id, position)
    }

    pub fn stop(&mut self) {
        self.playback.stop();
    }

    pub fn set_shuffle(&mut self, shuffled: bool) {
        self.playback.set_shuffle(shuffled);
    }

    pub fn set_repeat_one(&mut self, repeat_one: bool) {
        self.playback.set_repeat_one(repeat_one);
    }

    pub fn set_end_of_queue(&mut self, end_of_queue: EndOfQueue) {
        self.playback.set_end_of_queue(end_of_queue);
    }

    fn result(&self, index: usize) -> Result<Track, ListeningError> {
        self.results
            .get(index)
            .cloned()
            .ok_or(ListeningError::UnknownResult)
    }
}

impl<C, R, P, N> Listening<C, R, P, N>
where
    C: TrackCatalog + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer + VolumeControl,
    N: Randomness,
{
    pub fn volume(&self) -> Volume {
        self.playback.volume()
    }

    pub fn set_volume(&mut self, volume: Volume) -> Result<(), PlaybackError> {
        self.playback.set_volume(volume)
    }
}
