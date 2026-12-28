use std::time::Duration;

use orpheus_domain::{
    AfterFailure, AudioPlayer, CatalogError, EndOfQueue, FailureStreak, PlayQueue, PlayerError,
    PlayerStatus, Randomness, StreamResolver, Track, TrackCatalog, Volume, VolumeControl,
};

use crate::stream_cache::StreamCache;
use radio_loader::RadioLoader;

pub use error::PlaybackError;

mod error;
mod radio_loader;

/// YouTube URLs last longer than this.
const STREAM_LIFETIME: Duration = Duration::from_secs(60 * 60);

/// The listening session: unlike other use cases it keeps a state between actions.
pub struct Playback<C, R, P, N> {
    radio: RadioLoader<C>,
    streams: StreamCache<R>,
    player: P,
    randomness: N,
    queue: PlayQueue,
    /// Whether the player was handed the current track and not stopped since.
    playing: bool,
    retried: bool,
    failures: FailureStreak,
    skip_broken: bool,
}

impl<C, R, P, N> Playback<C, R, P, N>
where
    C: TrackCatalog + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
    N: Randomness,
{
    pub fn new(catalog: C, resolver: R, player: P, randomness: N) -> Self {
        Self {
            radio: RadioLoader::new(catalog),
            streams: StreamCache::new(resolver, STREAM_LIFETIME),
            player,
            randomness,
            queue: PlayQueue::default(),
            playing: false,
            retried: false,
            failures: FailureStreak::default(),
            skip_broken: false,
        }
    }

    pub fn queue(&self) -> &PlayQueue {
        &self.queue
    }

    /// The current track, paused or not. None once stopped or out of tracks.
    pub fn now_playing(&self) -> Option<&Track> {
        self.queue.current().filter(|_| self.playing)
    }

    pub fn play(&mut self, tracks: Vec<Track>, start: usize) -> Result<(), PlaybackError> {
        self.queue.load(tracks, start, &mut self.randomness)?;
        self.radio.cancel();
        self.failures.reset();
        self.start_current()
    }

    /// Returns whether the track started, which happens when nothing was queued.
    pub fn add(&mut self, track: Track) -> Result<bool, PlaybackError> {
        let was_empty = self.queue.current().is_none();
        self.queue.add(track);
        if was_empty {
            self.failures.reset();
            self.start_current()?;
        } else {
            self.prepare_next();
        }
        Ok(was_empty)
    }

    /// Returns whether another track started.
    pub fn play_next(&mut self) -> Result<bool, PlaybackError> {
        if self.queue.needs_radio() {
            self.request_radio();
            self.receive_radio()?;
        }
        if self.queue.skip().is_none() {
            return Ok(false);
        }
        self.failures.reset();
        self.start_current()?;
        Ok(true)
    }

    pub fn play_previous(&mut self) -> Result<(), PlaybackError> {
        self.queue.previous();
        self.failures.reset();
        self.start_current()
    }

    /// To call regularly: chains the next track once the current one is over, or
    /// skips it when it cannot be played. Returns whether another track started.
    pub fn advance_if_finished(&mut self) -> Result<bool, PlaybackError> {
        if self.radio.is_ready() {
            self.receive_radio()?;
            self.preload_upcoming();
        }
        match self.player.status() {
            PlayerStatus::Idle if self.skip_broken => self.move_on(PlayQueue::skip),
            PlayerStatus::Idle | PlayerStatus::Playing => Ok(false),
            PlayerStatus::Failed => {
                self.retry_current()?;
                Ok(false)
            }
            PlayerStatus::Finished => {
                self.failures.reset();
                self.move_on(PlayQueue::finish_current)
            }
        }
    }

    pub fn toggle_pause(&mut self) -> Result<(), PlaybackError> {
        Ok(self.player.toggle_pause()?)
    }

    /// How far into the current track it is.
    pub fn position(&mut self) -> Option<Duration> {
        if !self.playing {
            return None;
        }
        self.player.position()
    }

    /// Moves within a track, no further than its end. Ignored once another one took
    /// over, as the position was chosen along the former.
    pub fn seek(&mut self, track_id: &str, position: Duration) -> Result<(), PlaybackError> {
        let Some(track) = self.now_playing() else {
            return Err(PlayerError("nothing is playing".into()).into());
        };
        if track.id.to_string() != track_id {
            return Ok(());
        }
        let end = track.duration.unwrap_or(Duration::MAX);
        Ok(self.player.seek(position.min(end))?)
    }

    pub fn stop(&mut self) {
        self.skip_broken = false;
        self.halt();
    }

    pub fn set_shuffle(&mut self, shuffled: bool) {
        self.queue.set_shuffle(shuffled, &mut self.randomness);
        self.prepare_next();
    }

    pub fn set_repeat_one(&mut self, repeat_one: bool) {
        self.queue.set_repeat_one(repeat_one);
        self.prepare_next();
    }

    pub fn set_end_of_queue(&mut self, end_of_queue: EndOfQueue) {
        self.queue.set_end_of_queue(end_of_queue);
        self.radio.cancel();
        self.prepare_next();
    }

    /// Resolves the results in the background, so that picking one starts at once.
    pub fn preload(&self, results: &[Track]) {
        self.streams.preload(results);
    }

    /// Slow work started ahead of time: the radio and the next stream.
    pub fn prepare_next(&mut self) {
        if self.queue.needs_radio() {
            self.request_radio();
        }
        self.preload_upcoming();
    }

    fn preload_upcoming(&self) {
        if let Some(track) = self.queue.upcoming() {
            self.streams.preload_one(track);
        }
    }

    fn move_on(
        &mut self,
        step: fn(&mut PlayQueue) -> Option<&Track>,
    ) -> Result<bool, PlaybackError> {
        self.silence();
        self.skip_broken = false;
        if self.queue.needs_radio() {
            self.request_radio();
            self.receive_radio().inspect_err(|_| self.player.stop())?;
        }
        if step(&mut self.queue).is_none() {
            self.halt();
            return Ok(false);
        }
        self.start_current()?;
        Ok(true)
    }

    fn start_current(&mut self) -> Result<(), PlaybackError> {
        self.silence();
        let Some(track) = self.queue.current() else {
            return Ok(());
        };
        self.retried = false;
        self.skip_broken = false;
        let started = self
            .streams
            .get(track)
            .map_err(PlaybackError::from)
            .and_then(|url| Ok(self.player.play(track, &url)?));
        self.playing = started.is_ok();
        started.inspect_err(|_| self.give_up_current())
    }

    /// A refused stream is replaced once by a reliable one before giving up.
    fn retry_current(&mut self) -> Result<(), PlaybackError> {
        self.silence();
        let Some(track) = self.queue.current() else {
            return Ok(());
        };
        if self.retried {
            self.streams.forget(&track.id);
            self.give_up_current();
            return Err(PlayerError("the track could not be played".into()).into());
        }
        self.retried = true;
        let started = self
            .streams
            .get_reliable(track)
            .map_err(PlaybackError::from)
            .and_then(|url| Ok(self.player.play(track, &url)?));
        self.playing = started.is_ok();
        started.inspect_err(|_| self.give_up_current())
    }

    /// Between two tracks.
    fn silence(&mut self) {
        self.player.interrupt();
        self.playing = false;
    }

    /// Nothing comes next.
    fn halt(&mut self) {
        self.player.stop();
        self.playing = false;
    }

    /// The next call to `advance_if_finished` will skip the track.
    fn give_up_current(&mut self) {
        self.skip_broken = self.failures.record() == AfterFailure::Skip;
        if !self.skip_broken {
            self.halt();
        }
    }

    fn request_radio(&mut self) {
        if let Some(seed) = self.queue.current() {
            self.radio.request(seed);
        }
    }

    /// Adds the requested radio to the queue, waiting for it if needed.
    fn receive_radio(&mut self) -> Result<(), CatalogError> {
        let tracks = self.radio.receive()?;
        self.queue.extend_unique(tracks);
        Ok(())
    }
}

impl<C, R, P, N> Playback<C, R, P, N>
where
    P: VolumeControl,
{
    pub fn volume(&self) -> Volume {
        self.player.volume()
    }

    pub fn set_volume(&mut self, volume: Volume) -> Result<(), PlaybackError> {
        Ok(self.player.set_volume(volume)?)
    }
}
