use std::time::Duration;

use orpheus_domain::{
    AfterFailure, AudioPlayer, FailureStreak, PlayerError, PlayerStatus, StreamResolver, Track,
    TrackId, Volume, VolumeControl,
};

use crate::stream_cache::StreamCache;

pub use error::PlayTrackError;

mod error;

/// YouTube URLs last longer than this.
const STREAM_LIFETIME: Duration = Duration::from_secs(60 * 60);

/// What became of the track handed to the player.
pub(crate) enum Progress {
    Ongoing,
    Finished,
    GivenUp,
}

/// Makes one track heard, and keeps track of the ones that cannot be.
pub struct PlayTrack<R, P> {
    streams: StreamCache<R>,
    player: P,
    /// The track handed to the player and not stopped since.
    current: Option<Track>,
    /// How many tracks were started, which numbers the current one.
    plays: u64,
    failures: FailureStreak,
}

impl<R, P> PlayTrack<R, P>
where
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
{
    pub(crate) fn new(resolver: R, player: P) -> Self {
        Self {
            streams: StreamCache::new(resolver, STREAM_LIFETIME),
            player,
            current: None,
            plays: 0,
            failures: FailureStreak::default(),
        }
    }

    /// To call when where a track is played from has changed.
    pub(crate) fn forget_stream(&self, track: &TrackId) {
        self.streams.forget(track);
    }

    /// The track being heard, paused or not.
    pub fn current(&self) -> Option<&Track> {
        self.current.as_ref()
    }

    /// The current track, numbered so that playing it again can be told apart.
    pub(crate) fn current_play(&self) -> Option<(u64, &Track)> {
        self.current.as_ref().map(|track| (self.plays, track))
    }

    pub fn toggle_pause(&mut self) -> Result<(), PlayTrackError> {
        Ok(self.player.toggle_pause()?)
    }

    pub fn paused(&self) -> Option<bool> {
        self.current.as_ref()?;
        self.player.paused()
    }

    /// How far into the current track it is.
    pub fn position(&mut self) -> Option<Duration> {
        self.current.as_ref()?;
        self.player.position()
    }

    /// Moves within a track. Ignored once another one took over, as the position was
    /// chosen along the former.
    pub fn seek(&mut self, track_id: &str, position: Duration) -> Result<(), PlayTrackError> {
        let Some(track) = &self.current else {
            return Err(PlayerError("nothing is playing".into()).into());
        };
        if track.id.to_string() != track_id {
            return Ok(());
        }
        Ok(self.player.seek(track.reachable_position(position))?)
    }

    pub fn stop(&mut self) {
        self.failures.cancel_skip();
        self.halt();
    }

    pub(crate) fn start(&mut self, track: &Track) -> Result<(), PlayTrackError> {
        self.silence();
        self.plays += 1;
        self.failures.next_track();
        let url = self.streams.get(track).map_err(PlayTrackError::from);
        let started = url.and_then(|url| Ok(self.player.play(track, &url)?));
        match &started {
            Ok(()) => self.current = Some(track.clone()),
            Err(_) => self.give_up(),
        }
        started
    }

    /// Replaces a refused stream, and says what became of the track.
    pub(crate) fn progress(&mut self) -> Result<Progress, PlayTrackError> {
        Ok(match self.player.status() {
            PlayerStatus::Idle if self.failures.is_skipping() => Progress::GivenUp,
            PlayerStatus::Idle | PlayerStatus::Playing => Progress::Ongoing,
            PlayerStatus::Failed => {
                self.retry()?;
                Progress::Ongoing
            }
            PlayerStatus::Finished => Progress::Finished,
        })
    }

    /// The listener chose a track, or one was played until its end.
    pub(crate) fn forgive_failures(&mut self) {
        self.failures.reset();
    }

    /// Between two tracks.
    pub(crate) fn silence(&mut self) {
        self.player.interrupt();
        self.current = None;
        self.failures.cancel_skip();
    }

    /// Nothing comes next.
    pub(crate) fn halt(&mut self) {
        self.player.stop();
        self.current = None;
    }

    /// Resolves the tracks in the background, so that picking one starts at once.
    pub(crate) fn preload(&self, tracks: &[Track]) {
        self.streams.preload(tracks);
    }

    pub(crate) fn preload_one(&self, track: &Track) {
        self.streams.preload_one(track);
    }

    /// A refused stream is replaced once by a reliable one before giving up.
    fn retry(&mut self) -> Result<(), PlayTrackError> {
        self.player.interrupt();
        let Some(track) = self.current.take() else {
            return Ok(());
        };
        if self.failures.refused() != AfterFailure::Retry {
            self.streams.forget(&track.id);
            self.halt_unless_skipping();
            return Err(PlayerError("the track could not be played".into()).into());
        }
        let url = self
            .streams
            .get_reliable(&track)
            .map_err(PlayTrackError::from);
        let started = url.and_then(|url| Ok(self.player.play(&track, &url)?));
        match &started {
            Ok(()) => self.current = Some(track),
            Err(_) => self.give_up(),
        }
        started
    }

    fn give_up(&mut self) {
        self.failures.give_up();
        self.halt_unless_skipping();
    }

    /// A track about to be skipped leaves the player for the next one.
    fn halt_unless_skipping(&mut self) {
        if !self.failures.is_skipping() {
            self.halt();
        }
    }
}

impl<R, P: VolumeControl> PlayTrack<R, P> {
    pub fn volume(&self) -> Volume {
        self.player.volume()
    }

    pub fn set_volume(&mut self, volume: Volume) -> Result<(), PlayTrackError> {
        Ok(self.player.set_volume(volume)?)
    }
}
