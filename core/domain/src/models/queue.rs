use crate::{QueueError, Randomness, Track};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EndOfQueue {
    #[default]
    Radio,
    Stop,
    Repeat,
}

#[derive(Debug, Default)]
pub struct Queue {
    tracks: Vec<Track>,
    /// Indexes of `tracks` in playing order, so that shuffling can be undone.
    order: Vec<usize>,
    position: usize,
    shuffled: bool,
    repeat_one: bool,
    end_of_queue: EndOfQueue,
}

impl Queue {
    /// Replaces the queue. Shuffling, once chosen, applies to it too.
    pub fn load(
        &mut self,
        tracks: Vec<Track>,
        start: usize,
        randomness: &mut impl Randomness,
    ) -> Result<(), QueueError> {
        if start >= tracks.len() {
            return Err(QueueError::UnknownPosition);
        }
        self.order = (0..tracks.len()).collect();
        self.tracks = tracks;
        self.position = start;
        self.set_shuffle(self.shuffled, randomness);
        Ok(())
    }

    pub fn add(&mut self, track: Track) {
        self.order.push(self.tracks.len());
        self.tracks.push(track);
    }

    /// Appends the tracks that are not queued yet.
    pub fn extend_unique(&mut self, tracks: Vec<Track>) {
        for track in tracks {
            if !self.tracks.iter().any(|queued| queued.id == track.id) {
                self.add(track);
            }
        }
    }

    pub fn current(&self) -> Option<&Track> {
        self.at(self.position)
    }

    /// The queued tracks, in playing order.
    pub fn tracks(&self) -> impl Iterator<Item = &Track> {
        self.order.iter().map(|&index| &self.tracks[index])
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn is_shuffled(&self) -> bool {
        self.shuffled
    }

    pub fn is_repeating_one(&self) -> bool {
        self.repeat_one
    }

    pub fn end_of_queue(&self) -> EndOfQueue {
        self.end_of_queue
    }

    /// The track that follows when the current one ends.
    pub fn upcoming(&self) -> Option<&Track> {
        if self.repeat_one {
            return self.current();
        }
        self.at(self.next_position()?)
    }

    /// The track `skip` moves to.
    pub fn following(&self) -> Option<&Track> {
        self.at(self.next_position()?)
    }

    /// Whether `skip` can lead anywhere, counting the radio still to come.
    pub fn can_skip(&self) -> bool {
        self.next_position().is_some() || self.needs_radio()
    }

    /// The current track played until its end.
    pub fn finish_current(&mut self) -> Option<&Track> {
        if self.repeat_one {
            return self.current();
        }
        self.skip()
    }

    /// Moves to the next track, even when the current one is repeated.
    pub fn skip(&mut self) -> Option<&Track> {
        self.position = self.next_position()?;
        self.current()
    }

    pub fn previous(&mut self) -> Option<&Track> {
        self.position = self.position.saturating_sub(1);
        self.current()
    }

    pub fn needs_radio(&self) -> bool {
        self.end_of_queue == EndOfQueue::Radio
            && !self.repeat_one
            && !self.tracks.is_empty()
            && self.position + 1 == self.order.len()
    }

    pub fn set_shuffle(&mut self, shuffled: bool, randomness: &mut impl Randomness) {
        self.shuffled = shuffled;
        let Some(&current) = self.order.get(self.position) else {
            return;
        };
        self.order = (0..self.tracks.len()).collect();
        if !shuffled {
            self.position = current;
            return;
        }
        self.order.swap(0, current);
        for last in (2..self.order.len()).rev() {
            self.order.swap(last, 1 + randomness.below(last));
        }
        self.position = 0;
    }

    pub fn set_repeat_one(&mut self, repeat_one: bool) {
        self.repeat_one = repeat_one;
    }

    pub fn set_end_of_queue(&mut self, end_of_queue: EndOfQueue) {
        self.end_of_queue = end_of_queue;
    }

    fn at(&self, position: usize) -> Option<&Track> {
        self.order.get(position).map(|&index| &self.tracks[index])
    }

    fn next_position(&self) -> Option<usize> {
        let next = self.position + 1;
        if next < self.order.len() {
            return Some(next);
        }
        (self.end_of_queue == EndOfQueue::Repeat && !self.order.is_empty()).then_some(0)
    }
}
