use std::time::Duration;

use crate::models::Track;

/// So close to its end, a track is heard again from its beginning.
const ALMOST_OVER: Duration = Duration::from_secs(10);

/// Where the listening was left, to pick it up from there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumePoint {
    track: Track,
    position: Duration,
}

impl ResumePoint {
    pub fn new(track: Track, position: Duration) -> Self {
        let over = track
            .duration
            .is_some_and(|duration| position + ALMOST_OVER >= duration);
        Self {
            position: if over { Duration::ZERO } else { position },
            track,
        }
    }

    pub fn track(&self) -> &Track {
        &self.track
    }

    pub fn position(&self) -> Duration {
        self.position
    }

    pub fn into_parts(self) -> (Track, Duration) {
        (self.track, self.position)
    }
}
