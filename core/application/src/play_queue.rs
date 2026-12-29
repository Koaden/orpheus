use std::time::Duration;

use orpheus_domain::{
    AudioPlayer, CatalogError, Queue, Randomness, Repeat, StreamResolver, Track, TrackCatalog,
};

use crate::play_track::{PlayTrack, PlayTrackError, Progress};
use radio_loader::RadioLoader;

pub use error::PlayQueueError;

mod error;
mod radio_loader;

/// Chooses which track is played: the queue and what comes after it.
pub(crate) struct PlayQueue<C, N> {
    queue: Queue,
    radio: RadioLoader<C>,
    randomness: N,
}

impl<C, N> PlayQueue<C, N>
where
    C: TrackCatalog + Clone + Send + 'static,
    N: Randomness,
{
    pub(crate) fn new(catalog: C, randomness: N) -> Self {
        Self {
            queue: Queue::default(),
            radio: RadioLoader::new(catalog),
            randomness,
        }
    }

    pub(crate) fn queue(&self) -> &Queue {
        &self.queue
    }

    pub(crate) fn play<R, P>(
        &mut self,
        tracks: Vec<Track>,
        start: Option<usize>,
        shuffled: bool,
        track: &mut PlayTrack<R, P>,
    ) -> Result<(), PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        self.queue.set_shuffle(shuffled, &mut self.randomness);
        match start {
            Some(start) => self.queue.load(tracks, start, &mut self.randomness)?,
            None => self.queue.load_whole(tracks, &mut self.randomness)?,
        }
        self.radio.cancel();
        track.forgive_failures();
        self.start_current(track)
    }

    /// Sets up a track to be resumed where it was left.
    pub(crate) fn cue<R, P>(
        &mut self,
        cued: Track,
        from: Duration,
        track: &mut PlayTrack<R, P>,
    ) -> Result<(), PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        track.cue(&cued, from);
        self.queue.load(vec![cued], 0, &mut self.randomness)?;
        Ok(())
    }

    /// Starts the track waiting to be resumed, pauses or resumes otherwise.
    pub(crate) fn toggle_pause<R, P>(
        &mut self,
        track: &mut PlayTrack<R, P>,
    ) -> Result<(), PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        let (Some(from), Some(current)) = (track.cued_at(), self.queue.current()) else {
            return Ok(track.toggle_pause()?);
        };
        if !track.can_play(current) {
            return Err(PlayTrackError::Offline.into());
        }
        track.start_from(current, from)?;
        self.prepare_next(track);
        Ok(())
    }

    /// Returns whether the added track started, which happens when nothing was queued.
    pub(crate) fn add<R, P>(
        &mut self,
        added: Track,
        track: &mut PlayTrack<R, P>,
    ) -> Result<bool, PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        let was_empty = self.queue.current().is_none();
        self.queue.add(added);
        if was_empty {
            track.forgive_failures();
            self.start_current(track)?;
        } else {
            self.prepare_next(track);
        }
        Ok(was_empty)
    }

    /// Returns whether another track started.
    pub(crate) fn next<R, P>(&mut self, track: &mut PlayTrack<R, P>) -> Result<bool, PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        if self.needs_radio(track) {
            self.request_radio();
            self.receive_radio()?;
        }
        if self.queue.skip().is_none() {
            return Ok(false);
        }
        track.forgive_failures();
        self.start_current(track)?;
        Ok(true)
    }

    pub(crate) fn previous<R, P>(
        &mut self,
        track: &mut PlayTrack<R, P>,
    ) -> Result<(), PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        while self
            .queue
            .previous()
            .is_some_and(|back| !track.can_play(back))
            && self.queue.position() > 0
        {}
        track.forgive_failures();
        self.start_current(track)
    }

    pub(crate) fn skip_to<R, P>(
        &mut self,
        position: usize,
        track: &mut PlayTrack<R, P>,
    ) -> Result<(), PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        self.queue.skip_to(position)?;
        track.forgive_failures();
        self.start_current(track)
    }

    /// Chains the next track once the current one is over, or skips it when it cannot
    /// be played. Returns whether another track started.
    pub(crate) fn advance_if_finished<R, P>(
        &mut self,
        track: &mut PlayTrack<R, P>,
    ) -> Result<bool, PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        if self.radio.is_ready() {
            self.receive_radio()?;
            self.preload_upcoming(track);
        }
        match track.progress()? {
            Progress::Ongoing => Ok(false),
            Progress::GivenUp => self.move_on(Queue::skip, track),
            Progress::Finished => {
                track.forgive_failures();
                self.move_on(Queue::finish_current, track)
            }
        }
    }

    pub(crate) fn set_shuffle<R, P>(&mut self, shuffled: bool, track: &PlayTrack<R, P>)
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        self.queue.set_shuffle(shuffled, &mut self.randomness);
        self.prepare_next(track);
    }

    pub(crate) fn set_repeat<R, P>(&mut self, repeat: Repeat, track: &PlayTrack<R, P>)
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        self.queue.set_repeat(repeat);
        self.radio.cancel();
        self.prepare_next(track);
    }

    pub(crate) fn remove<R, P>(
        &mut self,
        position: usize,
        track: &PlayTrack<R, P>,
    ) -> Result<(), PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        self.queue.remove(position)?;
        self.prepare_next(track);
        Ok(())
    }

    pub(crate) fn move_track<R, P>(
        &mut self,
        from: usize,
        to: usize,
        track: &PlayTrack<R, P>,
    ) -> Result<(), PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        self.queue.move_track(from, to)?;
        self.prepare_next(track);
        Ok(())
    }

    fn move_on<R, P>(
        &mut self,
        step: fn(&mut Queue) -> Option<&Track>,
        track: &mut PlayTrack<R, P>,
    ) -> Result<bool, PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        track.silence();
        if self.needs_radio(track) {
            self.request_radio();
            self.receive_radio().inspect_err(|_| track.halt())?;
        }
        if step(&mut self.queue).is_none() {
            track.halt();
            return Ok(false);
        }
        self.start_current(track)?;
        Ok(true)
    }

    fn start_current<R, P>(&mut self, track: &mut PlayTrack<R, P>) -> Result<(), PlayQueueError>
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        self.skip_unplayable(track);
        let Some(current) = self.queue.current() else {
            track.silence();
            return Ok(());
        };
        // Kept in sight, to be played once back online.
        if !track.can_play(current) {
            track.cue(current, Duration::ZERO);
            return Err(PlayTrackError::Offline.into());
        }
        track.start(current)?;
        self.prepare_next(track);
        Ok(())
    }

    /// Moves on to the first track that can be heard. Stays put when none can.
    fn skip_unplayable<R, P>(&mut self, track: &PlayTrack<R, P>)
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        let position = self.queue.position();
        let wraps = self.queue.repeat() == Repeat::All;
        let reachable = self
            .queue
            .tracks()
            .enumerate()
            .any(|(at, queued)| (wraps || at >= position) && track.can_play(queued));
        while reachable && self.queue.current().is_some_and(|at| !track.can_play(at)) {
            self.queue.skip();
        }
    }

    /// There is none to be had offline.
    fn needs_radio<R, P>(&self, track: &PlayTrack<R, P>) -> bool
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        !track.offline() && self.queue.needs_radio()
    }

    /// Slow work started ahead of time: the radio and the next stream.
    fn prepare_next<R, P>(&mut self, track: &PlayTrack<R, P>)
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        if self.needs_radio(track) {
            self.request_radio();
        }
        self.preload_upcoming(track);
    }

    fn preload_upcoming<R, P>(&self, track: &PlayTrack<R, P>)
    where
        R: StreamResolver + Send + Sync + 'static,
        P: AudioPlayer,
    {
        let upcoming = self.queue.upcoming();
        if let Some(upcoming) = upcoming.filter(|next| track.can_play(next)) {
            track.preload_one(upcoming);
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
