use std::collections::VecDeque;

use crate::{QueueError, Randomness, Track};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Repeat {
    /// Nothing is repeated: the radio follows the last track.
    #[default]
    Off,
    All,
    One,
}

#[derive(Debug, Default)]
pub struct Queue {
    tracks: Vec<Track>,
    /// Indexes of `tracks` in playing order, so that shuffling can be undone.
    order: Vec<usize>,
    position: usize,
    shuffled: bool,
    repeat: Repeat,
    /// Added by hand and waiting: they play before the rest of `order`.
    added: VecDeque<Track>,
}

impl Queue {
    /// Replaces what was started, keeping the tracks added by hand. Shuffling, once
    /// chosen, applies to it too.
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

    /// Plays after the tracks already added by hand, or at once when nothing is queued.
    pub fn add(&mut self, track: Track) {
        if self.order.is_empty() {
            self.append(track);
        } else {
            self.added.push_back(track);
        }
    }

    /// Appends the tracks that are not queued yet.
    pub fn extend_unique(&mut self, tracks: Vec<Track>) {
        for track in tracks {
            let mut queued = self.tracks.iter().chain(&self.added);
            if !queued.any(|queued| queued.id == track.id) {
                self.append(track);
            }
        }
    }

    pub fn current(&self) -> Option<&Track> {
        self.at(self.position)
    }

    /// The queued tracks, in playing order.
    pub fn tracks(&self) -> impl Iterator<Item = &Track> {
        let started = self.order.len().min(self.position + 1);
        let (played, rest) = self.order.split_at(started);
        let track = |&index: &usize| &self.tracks[index];
        played
            .iter()
            .map(track)
            .chain(&self.added)
            .chain(rest.iter().map(track))
    }

    /// How many tracks added by hand are waiting, right after the current one.
    pub fn added_count(&self) -> usize {
        self.added.len()
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn is_shuffled(&self) -> bool {
        self.shuffled
    }

    pub fn repeat(&self) -> Repeat {
        self.repeat
    }

    /// The track that follows when the current one ends.
    pub fn upcoming(&self) -> Option<&Track> {
        if self.repeat == Repeat::One {
            return self.current();
        }
        self.following()
    }

    /// The track `skip` moves to.
    pub fn following(&self) -> Option<&Track> {
        self.added
            .front()
            .or_else(|| self.at(self.next_position()?))
    }

    /// Whether `skip` can lead anywhere, counting the radio still to come.
    pub fn can_skip(&self) -> bool {
        self.following().is_some() || self.needs_radio()
    }

    /// The current track played until its end.
    pub fn finish_current(&mut self) -> Option<&Track> {
        if self.repeat == Repeat::One {
            return self.current();
        }
        self.skip()
    }

    /// Moves to the next track, even when the current one is repeated.
    pub fn skip(&mut self) -> Option<&Track> {
        match self.added.pop_front() {
            Some(track) => self.insert_next(track),
            None => self.position = self.next_position()?,
        }
        self.current()
    }

    pub fn previous(&mut self) -> Option<&Track> {
        self.position = self.position.saturating_sub(1);
        self.current()
    }

    pub fn needs_radio(&self) -> bool {
        self.repeat == Repeat::Off
            && self.added.is_empty()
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

    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.repeat = repeat;
    }

    fn append(&mut self, track: Track) {
        self.order.push(self.tracks.len());
        self.tracks.push(track);
    }

    /// Makes a track current, leaving it after the previous one once shuffle is off.
    fn insert_next(&mut self, track: Track) {
        let index = self.order[self.position] + 1;
        self.tracks.insert(index, track);
        for queued in &mut self.order {
            if *queued >= index {
                *queued += 1;
            }
        }
        self.position += 1;
        self.order.insert(self.position, index);
    }

    fn at(&self, position: usize) -> Option<&Track> {
        self.order.get(position).map(|&index| &self.tracks[index])
    }

    fn next_position(&self) -> Option<usize> {
        let next = self.position + 1;
        if next < self.order.len() {
            return Some(next);
        }
        (self.repeat == Repeat::All && !self.order.is_empty()).then_some(0)
    }
}
