use std::collections::HashSet;
use std::time::Duration;

use orpheus_domain::{
    AudioPlayer, CatalogError, DownloadLibrary, ListeningHistory, PlaylistLibrary, Queue,
    QueueSnapshot, RadioNeed, Randomness, Repeat, StreamResolver, Track, TrackCatalog, TrackId,
};

use crate::play_track::{PlayTrack, PlayTrackError, Progress};
use crate::radio::Radio;

pub use error::PlayQueueError;

mod error;

/// Chooses which track is played, the queue and what comes after it, and plays it.
pub(crate) struct PlayQueue<C, R, P, N, L> {
    track: PlayTrack<R, P>,
    queue: Queue,
    radio: Radio<C, L>,
    randomness: N,
}

impl<C, R, P, N, L> PlayQueue<C, R, P, N, L>
where
    C: TrackCatalog + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
    N: Randomness,
    L: ListeningHistory + PlaylistLibrary + DownloadLibrary,
{
    pub(crate) fn new(catalog: C, library: L, track: PlayTrack<R, P>, randomness: N) -> Self {
        Self {
            track,
            queue: Queue::default(),
            radio: Radio::new(catalog, library),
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

    /// Offline, only what is on the device plays, and the radio comes from there.
    pub(crate) fn limit_to(&mut self, on_device: Option<HashSet<TrackId>>) {
        self.track.limit_to(on_device);
        self.ask_radio_again();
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
        self.radio.cancel();
        self.track.forgive_failures();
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
            self.ask_radio_again();
        }
        Ok(was_empty)
    }

    /// Returns whether another track started.
    pub(crate) fn next(&mut self) -> Result<bool, PlayQueueError> {
        if self.radio_need() == RadioNeed::Now {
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
            match self.receive_radio() {
                Ok(()) => self.preload_upcoming(),
                // Asked too early to matter yet: it is asked again.
                Err(error) if self.radio_need() != RadioNeed::Now => {
                    log::warn!("radio not loaded: {error}");
                }
                Err(error) => return Err(error.into()),
            }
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
        self.ask_radio_again();
    }

    pub(crate) fn remove(&mut self, position: usize) -> Result<(), PlayQueueError> {
        self.queue.remove(position)?;
        self.ask_radio_again();
        Ok(())
    }

    pub(crate) fn move_track(&mut self, from: usize, to: usize) -> Result<(), PlayQueueError> {
        self.queue.move_track(from, to)?;
        self.ask_radio_again();
        Ok(())
    }

    fn move_on(&mut self, step: fn(&mut Queue) -> Option<&Track>) -> Result<bool, PlayQueueError> {
        self.track.silence();
        if self.radio_need() == RadioNeed::Now {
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

    fn radio_need(&self) -> RadioNeed {
        self.queue.radio_need(|track| self.track.can_play(track))
    }

    /// Slow work started ahead of time: the radio and the next stream.
    fn prepare_next(&mut self) {
        if self.radio_need() != RadioNeed::No {
            self.request_radio();
        }
        self.preload_upcoming();
    }

    /// The pending radio was asked from a queue that has changed.
    fn ask_radio_again(&mut self) {
        self.radio.cancel();
        self.prepare_next();
    }

    fn preload_upcoming(&self) {
        let upcoming = self.queue.upcoming();
        if let Some(upcoming) = upcoming.filter(|next| self.track.can_play(next)) {
            self.track.preload_one(upcoming);
        }
    }

    fn request_radio(&mut self) {
        let offline = self.track.offline();
        self.radio
            .request(&self.queue, offline, &mut self.randomness);
    }

    /// Adds the requested radio to the queue, waiting for it if needed.
    fn receive_radio(&mut self) -> Result<(), CatalogError> {
        let tracks = self.radio.receive(&self.queue, &mut self.randomness)?;
        self.queue.extend_radio(tracks);
        Ok(())
    }
}
