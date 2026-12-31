//! What goes on once what was chosen is over.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hash};
use std::time::Duration;

use super::{AlbumId, Heard, Queue, Track, TrackId};
use crate::Randomness;

/// How many tracks a radio adds at most.
const LENGTH: usize = 25;
/// How many chosen tracks seed the radio, besides the last queued one.
const RANDOM_SEEDS: usize = 2;
/// A track left before that was not wanted.
const SKIPPED_UNDER: Duration = Duration::from_secs(30);
const SKIPS_TO_REJECT: usize = 2;
const PLAYS_TO_FAVOUR: usize = 3;

/// What a radio is asked from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seeds {
    /// The album all that was chosen comes from.
    pub album: Option<AlbumId>,
    /// Each has a radio of its own, to blend: all there is without an album, and what
    /// to fall back on with one.
    pub tracks: Vec<Track>,
}

impl Seeds {
    /// The last queued track, which the listening goes on from, and a few of those
    /// chosen, which keep the radio from drifting.
    pub fn of(queue: &Queue, randomness: &mut impl Randomness) -> Self {
        let chosen: Vec<&Track> = queue.chosen().collect();
        let album = shared_album(&chosen);
        let Some(last) = queue.tracks().last() else {
            return Self {
                album,
                tracks: Vec::new(),
            };
        };
        let mut others: Vec<&Track> = chosen;
        others.retain(|track| track.id() != last.id());
        let mut tracks = vec![last.clone()];
        while tracks.len() <= RANDOM_SEEDS && !others.is_empty() {
            tracks.push(others.swap_remove(randomness.below(others.len())).clone());
        }
        Self { album, tracks }
    }
}

/// None for a single track, which has a radio of its own.
fn shared_album(tracks: &[&Track]) -> Option<AlbumId> {
    let [first, _, ..] = tracks else {
        return None;
    };
    let album = first.album.as_ref()?;
    let shared = tracks
        .iter()
        .all(|track| track.album.as_ref() == Some(album));
    shared.then(|| album.clone())
}

/// One track of each radio in turn, each once, without what is left out.
pub fn blend<S: BuildHasher>(mixes: Vec<Vec<Track>>, left_out: &HashSet<TrackId, S>) -> Vec<Track> {
    round_robin(mixes, Track::id, left_out, LENGTH)
}

/// One item of each list in turn, each once, without what is left out.
pub(super) fn round_robin<T, K, S>(
    lists: Vec<Vec<T>>,
    key: impl Fn(&T) -> &K,
    left_out: &HashSet<K, S>,
    length: usize,
) -> Vec<T>
where
    K: Clone + Eq + Hash,
    S: BuildHasher,
{
    let mut taken: HashSet<K> = left_out.iter().cloned().collect();
    let mut lists: Vec<_> = lists.into_iter().map(Vec::into_iter).collect();
    let mut picked = Vec::new();
    while picked.len() < length && !lists.is_empty() {
        lists.retain_mut(|list| {
            let fresh = list.find(|item| !taken.contains(key(item)));
            let Some(item) = fresh else {
                return false;
            };
            if picked.len() < length {
                taken.insert(key(&item).clone());
                picked.push(item);
            }
            true
        });
    }
    picked
}

/// A radio from the downloads: the artists of the chosen tracks first, then anything.
pub fn pick_downloaded<S: BuildHasher>(
    downloads: Vec<Track>,
    queue: &Queue,
    left_out: &HashSet<TrackId, S>,
    randomness: &mut impl Randomness,
) -> Vec<Track> {
    let artists: HashSet<String> = queue.chosen().flat_map(artists_of).collect();
    let (mut close, mut others): (Vec<Track>, Vec<Track>) = downloads
        .into_iter()
        .filter(|track| !left_out.contains(track.id()))
        .partition(|track| artists_of(track).any(|artist| artists.contains(&artist)));
    shuffle(&mut close, randomness);
    shuffle(&mut others, randomness);
    close.into_iter().chain(others).take(LENGTH).collect()
}

fn shuffle(tracks: &mut [Track], randomness: &mut impl Randomness) {
    for last in (1..tracks.len()).rev() {
        tracks.swap(last, randomness.below(last + 1));
    }
}

/// Who made a track, to compare: sources do not all identify artists, but all name them.
fn artists_of(track: &Track) -> impl Iterator<Item = String> + '_ {
    let credited = track.credits.iter().map(|credit| credit.name.as_str());
    let named = track.credits.is_empty().then_some(track.artist.as_str());
    credited.chain(named).map(str::to_lowercase)
}

/// What the listener likes and passes over, told by the likes and the past listens.
#[derive(Debug, Default)]
pub struct Taste {
    liked: HashSet<TrackId>,
    rejected: HashSet<TrackId>,
    favourite_artists: HashSet<String>,
}

impl Taste {
    pub fn new(liked: &[Track], listens: &[Heard]) -> Self {
        let liked_ids: HashSet<TrackId> = liked.iter().map(|track| track.id().clone()).collect();
        let mut skips: HashMap<&TrackId, usize> = HashMap::new();
        let mut plays: HashMap<String, usize> = HashMap::new();
        for heard in listens {
            if was_skipped(heard) {
                *skips.entry(heard.track.id()).or_default() += 1;
            } else if was_played(heard) {
                for artist in artists_of(&heard.track) {
                    *plays.entry(artist).or_default() += 1;
                }
            }
        }
        let rejected = skips
            .into_iter()
            .filter(|(id, count)| *count >= SKIPS_TO_REJECT && !liked_ids.contains(id))
            .map(|(id, _)| id.clone())
            .collect();
        let played_often = plays
            .into_iter()
            .filter(|(_, count)| *count >= PLAYS_TO_FAVOUR)
            .map(|(artist, _)| artist);
        Self {
            favourite_artists: liked
                .iter()
                .flat_map(artists_of)
                .chain(played_often)
                .collect(),
            liked: liked_ids,
            rejected,
        }
    }

    /// Passed over too often to be offered again.
    pub fn rejected(&self) -> &HashSet<TrackId> {
        &self.rejected
    }

    /// Moves what is liked up, then the favourite artists, otherwise keeping the order.
    pub fn prefer(&self, tracks: &mut [Track]) {
        tracks.sort_by_key(|track| {
            if self.liked.contains(track.id()) {
                0
            } else if artists_of(track).any(|artist| self.favourite_artists.contains(&artist)) {
                1
            } else {
                2
            }
        });
    }
}

/// A track shorter than the limit cannot be skipped before it.
fn was_skipped(heard: &Heard) -> bool {
    let long_enough = heard.track.duration.is_none_or(|all| all > SKIPPED_UNDER);
    heard.listened < SKIPPED_UNDER && long_enough
}

/// Heard nearly to its end.
pub(super) fn was_played(heard: &Heard) -> bool {
    let duration = heard.track.duration;
    duration.is_none_or(|all| heard.listened >= all.mul_f32(0.8))
}
