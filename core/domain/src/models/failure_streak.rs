/// Beyond this, the cause is not the tracks: stop instead of skipping the whole queue.
const MAX_FAILURES_IN_A_ROW: u32 = 3;

/// What to do with a track that cannot be played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterFailure {
    Skip,
    Stop,
}

/// Tracks that could not be played one after the other.
#[derive(Debug, Default)]
pub struct FailureStreak {
    failures: u32,
}

impl FailureStreak {
    pub fn record(&mut self) -> AfterFailure {
        self.failures += 1;
        if self.failures < MAX_FAILURES_IN_A_ROW {
            AfterFailure::Skip
        } else {
            AfterFailure::Stop
        }
    }

    /// A track was played, or the listener chose another one.
    pub fn reset(&mut self) {
        self.failures = 0;
    }
}
