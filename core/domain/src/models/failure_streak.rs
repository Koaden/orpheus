/// Beyond this, the cause is not the tracks: stop instead of skipping the whole queue.
const MAX_FAILURES_IN_A_ROW: u32 = 3;

/// What to do with a track that cannot be played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterFailure {
    Retry,
    Skip,
    Stop,
}

/// Tracks that could not be played one after the other.
#[derive(Debug, Default)]
pub struct FailureStreak {
    failures: u32,
    retried: bool,
    skipping: bool,
}

impl FailureStreak {
    /// The player refused the current track, whose stream may be replaced once.
    pub fn refused(&mut self) -> AfterFailure {
        if self.retried {
            return self.give_up();
        }
        self.retried = true;
        AfterFailure::Retry
    }

    /// The current track cannot be played at all.
    pub fn give_up(&mut self) -> AfterFailure {
        self.failures += 1;
        self.skipping = self.failures < MAX_FAILURES_IN_A_ROW;
        if self.skipping {
            AfterFailure::Skip
        } else {
            AfterFailure::Stop
        }
    }

    /// Whether the track that was given up is still to be skipped.
    pub fn is_skipping(&self) -> bool {
        self.skipping
    }

    pub fn cancel_skip(&mut self) {
        self.skipping = false;
    }

    /// Another track starts, with its own retry.
    pub fn next_track(&mut self) {
        self.retried = false;
        self.skipping = false;
    }

    /// A track was played, or the listener chose another one.
    pub fn reset(&mut self) {
        self.failures = 0;
    }
}
