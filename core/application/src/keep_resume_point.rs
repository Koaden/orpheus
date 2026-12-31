use std::time::Duration;

use orpheus_domain::{LibraryError, Queue, QueueSnapshot, ResumeMemory, ResumePoint, Track};

/// How far a track may play past what was kept of it.
const KEEP_EVERY: Duration = Duration::from_secs(5);

/// Keeps where the listening is, by looking at the player regularly.
pub(crate) struct KeepResumePoint<M> {
    memory: M,
    kept: Option<ResumePoint>,
    seen: Option<Duration>,
    kept_queue: Option<QueueSnapshot>,
}

impl<M: ResumeMemory> KeepResumePoint<M> {
    pub(crate) fn new(memory: M) -> Self {
        Self {
            memory,
            kept: None,
            seen: None,
            kept_queue: None,
        }
    }

    pub(crate) fn remembered(&self) -> Result<Option<ResumePoint>, LibraryError> {
        self.memory.remembered_resume_point()
    }

    pub(crate) fn remembered_queue(&self) -> Result<Option<QueueSnapshot>, LibraryError> {
        self.memory.remembered_queue()
    }

    pub(crate) fn observe_queue(&mut self, queue: &Queue) -> Result<(), LibraryError> {
        let unchanged = self
            .kept_queue
            .as_ref()
            .is_some_and(|kept| queue.matches(kept));
        if queue.current().is_none() || unchanged {
            return Ok(());
        }
        let snapshot = queue.snapshot();
        self.memory.remember_queue(&snapshot)?;
        self.kept_queue = Some(snapshot);
        Ok(())
    }

    pub(crate) fn observe(
        &mut self,
        playing: Option<&Track>,
        position: Option<Duration>,
    ) -> Result<(), LibraryError> {
        let (Some(track), Some(position)) = (playing, position) else {
            return Ok(());
        };
        // At once when it pauses, as nothing tells when the app is killed.
        let still = self.seen.replace(position) == Some(position);
        let point = ResumePoint::new(track.clone(), position);
        let due = self.kept.as_ref().is_none_or(|kept| {
            kept.track().id() != point.track().id()
                || kept.position().abs_diff(point.position()) >= KEEP_EVERY
                || still && kept.position() != point.position()
        });
        if due {
            self.memory.remember_resume_point(&point)?;
            self.kept = Some(point);
        }
        Ok(())
    }
}
