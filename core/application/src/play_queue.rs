use std::time::Duration;

use orpheus_domain::{
    AudioPlayer, CatalogError, Queue, QueueSnapshot, Randomness, Repeat, StreamResolver, Track,
    TrackCatalog,
};

use crate::play_track::{PlayTrack, PlayTrackError, Progress};
use radio_loader::RadioLoader;

pub use error::PlayQueueError;

mod error;
mod radio_loader;

/// Chooses which track is played, the queue and what comes after it, and plays it.
pub(crate) struct PlayQueue<C, R, P, N> {
    track: PlayTrack<R, P>,
    queue: Queue,
    radio: RadioLoader<C>,
    randomness: N,
}

impl<C, R, P, N> PlayQueue<C, R, P, N>
where
    C: TrackCatalog + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
    N: Randomness,
{
    pub(crate) fn new(catalog: C, track: PlayTrack<R, P>, randomness: N) -> Self {
        Self {
            track,
            queue: Queue::default(),
            radio: RadioLoader::new(catalog),
            randomness,
        }
    }

    pub(crate) fn queue(&self) -> &Queue {
        &self.queue
    }

    pub(crate) fn track(&self) -> &PlayTrack<R, P> {
        &self.track
    }

    pub(crate) fn track_mut(&mut self) -> &mut PlayTrack<R, P> {
        &mut self.track
    }

    pub(crate) fn play(
        &mut self,
        tracks: Vec<Track>,
        start: Option<usize>,
        shuffled: bool,
    ) -> Result<(), PlayQueueError> {
        self.queue.set_shuffle(shuffled, &mut self.randomness);
        match start {
            Some(start) => self.queue.load(tracks, start, &mut self.randomness)?,
            None => self.queue.load_whole(tracks, &mut self.randomness)?,
        }
        self.radio.cancel();
        self.track.forgive_failures();
        self.start_current()
    }

    /// Sets up a queue kept earlier, its current track to be resumed where it was left.
    pub(crate) fn cue(
        &mut self,
        kept: QueueSnapshot,
        from: Duration,
    ) -> Result<(), PlayQueueError> {
        self.queue.restore(kept)?;
        if let Some(current) = self.queue.current() {
            self.track.cue(current, from);
        }
        Ok(())
    }

    /// Starts the track waiting to be resumed, pauses or resumes otherwise.
    pub(crate) fn toggle_pause(&mut self) -> Result<(), PlayQueueError> {
        let (Some(from), Some(current)) = (self.track.cued_at(), self.queue.current()) else {
            return Ok(self.track.toggle_pause()?);
        };
        if !self.track.can_play(current) {
            return Err(PlayTrackError::Offline.into());
        }
        self.track.start_from(current, from)?;
        self.prepare_next();
        Ok(())
    }

    /// Returns whether the added track started, which happens when nothing was queued.
    pub(crate) fn add(&mut self, added: Track) -> Result<bool, PlayQueueError> {
        let was_empty = self.queue.current().is_none();
        self.queue.add(added);
        if was_empty {
            self.track.forgive_failures();
            self.start_current()?;
        } else {
            self.prepare_next();
        }
        Ok(was_empty)
    }

    /// Returns whether another track started.
    pub(crate) fn next(&mut self) -> Result<bool, PlayQueueError> {
        if self.needs_radio() {
            self.request_radio();
            self.receive_radio()?;
        }
        if self.queue.skip().is_none() {
            return Ok(false);
        }
        self.track.forgive_failures();
        self.start_current()?;
        Ok(true)
    }

    pub(crate) fn previous(&mut self) -> Result<(), PlayQueueError> {
        while self
            .queue
            .previous()
            .is_some_and(|back| !self.track.can_play(back))
            && self.queue.position() > 0
        {}
        self.track.forgive_failures();
        self.start_current()
    }

    pub(crate) fn skip_to(&mut self, position: usize) -> Result<(), PlayQueueError> {
        self.queue.skip_to(position)?;
        self.track.forgive_failures();
        self.start_current()
    }

    /// Chains the next track once the current one is over, or skips it when it cannot
    /// be played. Returns whether another track started.
    pub(crate) fn advance_if_finished(&mut self) -> Result<bool, PlayQueueError> {
        if self.radio.is_ready() {
            self.receive_radio()?;
            self.preload_upcoming();
        }
        match self.track.progress()? {
            Progress::Ongoing => Ok(false),
            Progress::GivenUp => self.move_on(Queue::skip),
            Progress::Finished => {
                self.track.forgive_failures();
                self.move_on(Queue::finish_current)
            }
        }
    }

    pub(crate) fn set_shuffle(&mut self, shuffled: bool) {
        self.queue.set_shuffle(shuffled, &mut self.randomness);
        self.prepare_next();
    }

    pub(crate) fn set_repeat(&mut self, repeat: Repeat) {
        self.queue.set_repeat(repeat);
        self.radio.cancel();
        self.prepare_next();
    }

    pub(crate) fn remove(&mut self, position: usize) -> Result<(), PlayQueueError> {
        self.queue.remove(position)?;
        self.prepare_next();
        Ok(())
    }

    pub(crate) fn move_track(&mut self, from: usize, to: usize) -> Result<(), PlayQueueError> {
        self.queue.move_track(from, to)?;
        self.prepare_next();
        Ok(())
    }

    fn move_on(&mut self, step: fn(&mut Queue) -> Option<&Track>) -> Result<bool, PlayQueueError> {
        self.track.silence();
        if self.needs_radio() {
            self.request_radio();
            self.receive_radio().inspect_err(|_| self.track.halt())?;
        }
        if step(&mut self.queue).is_none() {
            self.track.halt();
            return Ok(false);
        }
        self.start_current()?;
        Ok(true)
    }

    fn start_current(&mut self) -> Result<(), PlayQueueError> {
        self.skip_unplayable();
        let Some(current) = self.queue.current() else {
            self.track.silence();
            return Ok(());
        };
        // Kept in sight, to be played once back online.
        if !self.track.can_play(current) {
            self.track.cue(current, Duration::ZERO);
            return Err(PlayTrackError::Offline.into());
        }
        self.track.start(current)?;
        self.prepare_next();
        Ok(())
    }

    /// Moves on to the first track that can be heard. Stays put when none can.
    fn skip_unplayable(&mut self) {
        let position = self.queue.position();
        let wraps = self.queue.repeat() == Repeat::All;
        let reachable = self
            .queue
            .tracks()
            .enumerate()
            .any(|(at, queued)| (wraps || at >= position) && self.track.can_play(queued));
        while reachable
            && self
                .queue
                .current()
                .is_some_and(|at| !self.track.can_play(at))
        {
            self.queue.skip();
        }
    }

    /// There is none to be had offline.
    fn needs_radio(&self) -> bool {
        !self.track.offline() && self.queue.needs_radio()
    }

    /// Slow work started ahead of time: the radio and the next stream.
    fn prepare_next(&mut self) {
        if self.needs_radio() {
            self.request_radio();
        }
        self.preload_upcoming();
    }

    fn preload_upcoming(&self) {
        let upcoming = self.queue.upcoming();
        if let Some(upcoming) = upcoming.filter(|next| self.track.can_play(next)) {
            self.track.preload_one(upcoming);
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
