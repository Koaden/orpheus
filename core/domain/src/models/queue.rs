use std::collections::{HashSet, VecDeque};

use crate::{QueueError, Randomness, Track, TrackId};

/// How many tracks left to hear have the radio prepared.
const RADIO_AHEAD: usize = 3;

/// How pressing it is to add a radio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadioNeed {
    No,
    /// Worth asking ahead of time.
    Soon,
    /// Nothing follows the current track.
    Now,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Repeat {
    /// Nothing is repeated: the radio follows the last track.
    #[default]
    Off,
    All,
    One,
}

/// The queue as it is heard, to set it up again at the next launch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueSnapshot {
    /// What was heard, then what follows, in playing order.
    pub tracks: Vec<Track>,
    /// Place of the current track in `tracks`.
    pub position: usize,
    /// Added by hand and waiting.
    pub added: Vec<Track>,
    /// Those the radio brought.
    pub radio: HashSet<TrackId>,
}

impl QueueSnapshot {
    /// A queue of one track.
    pub fn of(track: Track) -> Self {
        Self {
            tracks: vec![track],
            position: 0,
            added: Vec::new(),
            radio: HashSet::new(),
        }
    }

    pub fn current(&self) -> Option<&Track> {
        self.tracks.get(self.position)
    }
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
    /// Those the radio brought: the others are what the listener chose.
    radio: HashSet<TrackId>,
    /// Taken out by the listener: the radio does not bring them back.
    removed: HashSet<TrackId>,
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
        self.radio.clear();
        self.removed.clear();
        self.order = (0..tracks.len()).collect();
        self.tracks = tracks;
        self.position = start;
        self.set_shuffle(self.shuffled, randomness);
        Ok(())
    }

    /// Loads a list to be heard from its beginning: a shuffled one starts anywhere.
    pub fn load_whole(
        &mut self,
        tracks: Vec<Track>,
        randomness: &mut impl Randomness,
    ) -> Result<(), QueueError> {
        let start = match tracks.len() {
            count @ 1.. if self.shuffled => randomness.below(count),
            _ => 0,
        };
        self.load(tracks, start, randomness)
    }

    pub fn snapshot(&self) -> QueueSnapshot {
        QueueSnapshot {
            tracks: self.in_order().cloned().collect(),
            position: self.position,
            added: self.added.iter().cloned().collect(),
            radio: self.radio.clone(),
        }
    }

    /// Whether a snapshot still says what is queued, without taking another.
    pub fn matches(&self, snapshot: &QueueSnapshot) -> bool {
        self.position == snapshot.position
            && self.added.iter().eq(&snapshot.added)
            && self.in_order().eq(&snapshot.tracks)
    }

    /// Sets up a queue kept earlier. Its order is then the one shuffling comes back to.
    pub fn restore(&mut self, snapshot: QueueSnapshot) -> Result<(), QueueError> {
        if snapshot.current().is_none() {
            return Err(QueueError::UnknownPosition);
        }
        self.order = (0..snapshot.tracks.len()).collect();
        self.tracks = snapshot.tracks;
        self.position = snapshot.position;
        self.added = snapshot.added.into();
        self.radio = snapshot.radio;
        self.removed.clear();
        Ok(())
    }

    fn in_order(&self) -> impl Iterator<Item = &Track> {
        self.order.iter().map(|&index| &self.tracks[index])
    }

    /// Plays after the tracks already added by hand, or at once when nothing is queued.
    pub fn add(&mut self, track: Track) {
        self.radio.remove(track.id());
        self.removed.remove(track.id());
        if self.order.is_empty() {
            self.append(track);
        } else {
            self.added.push_back(track);
        }
    }

    /// Appends the tracks of a radio that are neither queued nor taken out.
    pub fn extend_radio(&mut self, tracks: Vec<Track>) {
        for track in tracks {
            let mut queued = self.tracks.iter().chain(&self.added);
            let known = queued.any(|queued| queued.id() == track.id());
            if !known && !self.removed.contains(track.id()) {
                self.radio.insert(track.id().clone());
                self.append(track);
            }
        }
    }

    pub fn removed(&self) -> &HashSet<TrackId> {
        &self.removed
    }

    /// The queued tracks the listener started or added, in playing order.
    pub fn chosen(&self) -> impl Iterator<Item = &Track> {
        self.tracks()
            .filter(|track| !self.radio.contains(track.id()))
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
        self.radio_need(|_| true) == RadioNeed::Now
    }

    /// `playable` leaves out what cannot be heard for now, which counts for nothing.
    pub fn radio_need(&self, playable: impl Fn(&Track) -> bool) -> RadioNeed {
        if self.repeat != Repeat::Off || !self.added.is_empty() || self.tracks.is_empty() {
            return RadioNeed::No;
        }
        let following = self.in_order().skip(self.position + 1);
        match following.filter(|track| playable(track)).count() {
            0 => RadioNeed::Now,
            count if count < RADIO_AHEAD => RadioNeed::Soon,
            _ => RadioNeed::No,
        }
    }

    /// Moves forward to a track still to come, at its place among `tracks`.
    pub fn skip_to(&mut self, position: usize) -> Result<(), QueueError> {
        for _ in 0..=self.coming_place(position)? {
            self.skip();
        }
        Ok(())
    }

    /// Takes out a track still to come, at its place among `tracks`.
    pub fn remove(&mut self, position: usize) -> Result<(), QueueError> {
        let place = self.coming_place(position)?;
        let taken = if place < self.added.len() {
            self.added.remove(place)
        } else {
            Some(self.take(position - self.added.len()))
        };
        self.removed.extend(taken.map(|track| track.id().clone()));
        Ok(())
    }

    /// Moves a track still to come to another place among those. Dropped among the
    /// tracks added by hand, it becomes one of them.
    pub fn move_track(&mut self, from: usize, to: usize) -> Result<(), QueueError> {
        let (source, target) = (self.coming_place(from)?, self.coming_place(to)?);
        let waiting = self.added.len();
        let was_added = source < waiting;
        let stays_added = if was_added {
            target < waiting
        } else {
            target < waiting && waiting > 0
        };
        match (was_added, stays_added) {
            (false, false) if self.shuffled => {
                let index = self.order.remove(from - waiting);
                self.order.insert(to - waiting, index);
            }
            _ => {
                let track = match self.added.remove(source) {
                    Some(track) => track,
                    None => self.take(from - waiting),
                };
                let waiting = self.added.len();
                if stays_added {
                    self.added.insert(target, track);
                } else {
                    self.insert(self.position + 1 + target - waiting, track);
                }
            }
        }
        Ok(())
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
        self.insert(self.position + 1, track);
        self.position += 1;
    }

    /// Puts a track at a place of the playing order. Shuffled, it goes after the current
    /// one in the list the shuffle can be undone to.
    fn insert(&mut self, place: usize, track: Track) {
        let index = if self.shuffled {
            self.order[self.position] + 1
        } else {
            place
        };
        self.tracks.insert(index, track);
        for queued in &mut self.order {
            if *queued >= index {
                *queued += 1;
            }
        }
        self.order.insert(place, index);
    }

    fn take(&mut self, place: usize) -> Track {
        let index = self.order.remove(place);
        for queued in &mut self.order {
            if *queued > index {
                *queued -= 1;
            }
        }
        self.tracks.remove(index)
    }

    /// Where a position stands among the tracks still to come.
    fn coming_place(&self, position: usize) -> Result<usize, QueueError> {
        let waiting = self.order.len() + self.added.len();
        match position.checked_sub(self.position + 1) {
            Some(place) if position < waiting => Ok(place),
            _ => Err(QueueError::UnknownPosition),
        }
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
