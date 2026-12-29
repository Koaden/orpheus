use std::time::Duration;

use orpheus_domain::{HistoryError, Listen, ListeningHistory, Track};

/// How much of a listen may be lost if the app is killed while playing.
const HOLD_EVERY: Duration = Duration::from_secs(10);

const RECENT_TRACKS: usize = 20;

struct Current {
    /// Tells apart two plays of the same track.
    play: u64,
    listen: Listen,
    held: Duration,
}

/// Puts what is heard into the history, by looking at the player regularly.
pub struct LogListens<H> {
    history: H,
    current: Option<Current>,
}

impl<H: ListeningHistory> LogListens<H> {
    pub fn new(history: H) -> Self {
        Self {
            history,
            current: None,
        }
    }

    /// Takes the track being heard, numbered by its play, and where the player is.
    /// Returns whether the recent tracks changed.
    pub fn observe(
        &mut self,
        playing: Option<(u64, &Track)>,
        position: Option<Duration>,
    ) -> Result<bool, HistoryError> {
        let mut changed = false;
        if self.current.as_ref().map(|current| current.play) != playing.map(|(play, _)| play) {
            changed = self.finish()?;
            self.current = playing.map(|(play, track)| Current {
                play,
                listen: Listen::new(track.clone()),
                held: Duration::ZERO,
            });
        }
        let (Some(current), Some(position)) = (&mut self.current, position) else {
            return Ok(changed);
        };
        let before = current.listen.listened;
        current.listen.heard_at(position);
        changed |= before.is_zero() && !current.listen.listened.is_zero();
        // Every so often while it plays, and at once when it pauses.
        let still = current.listen.listened == before;
        let unheld = current.listen.listened.saturating_sub(current.held);
        if unheld >= HOLD_EVERY || still && !unheld.is_zero() {
            current.held = current.listen.listened;
            self.history.hold(&current.listen)?;
        }
        Ok(changed)
    }

    /// Records the listen under way, if anything was heard of it.
    pub fn finish(&mut self) -> Result<bool, HistoryError> {
        match self.current.take() {
            Some(current) if !current.listen.listened.is_zero() => {
                self.history.record(&current.listen)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// The tracks listened to, most recent first, the one under way included.
    pub fn recent_tracks(&self) -> Result<Vec<Track>, HistoryError> {
        let mut recent = self.history.recent_tracks(RECENT_TRACKS)?;
        if let Some(current) = &self.current
            && !current.listen.listened.is_zero()
        {
            recent.retain(|track| track.id() != current.listen.track.id());
            recent.insert(0, current.listen.track.clone());
            recent.truncate(RECENT_TRACKS);
        }
        Ok(recent)
    }
}
