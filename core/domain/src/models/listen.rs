use std::time::Duration;

use crate::models::Track;

/// The longest step between two looks at the player that still counts as listening.
const LONGEST_STEP: Duration = Duration::from_secs(5);

/// A listen of the past, as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    pub track: Track,
    pub listened: Duration,
}

/// One time a track was heard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listen {
    pub track: Track,
    /// Time actually heard: pauses and jumps within the track are left out.
    pub listened: Duration,
    position: Duration,
}

impl Listen {
    pub fn new(track: Track) -> Self {
        Self {
            track,
            listened: Duration::ZERO,
            position: Duration::ZERO,
        }
    }

    /// Where the player is in the track now.
    pub fn heard_at(&mut self, position: Duration) {
        let step = position.checked_sub(self.position);
        self.listened += step
            .filter(|step| *step <= LONGEST_STEP)
            .unwrap_or_default();
        self.position = position;
    }
}
