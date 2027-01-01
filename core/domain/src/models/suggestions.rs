//! What is offered before anything is asked for, drawn from the artists listened to.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;
use std::time::{Duration, SystemTime};

use super::radio::{round_robin, was_played};
use super::{Album, AlbumId, ArtistId, Heard, Track, TrackId};

pub const MIXES: usize = 4;
pub const ALBUMS: usize = 8;
/// More than are offered, for one played or saved to be replaced at once.
const ALBUMS_KEPT: usize = 24;
/// Whose pages the albums are taken from.
pub const ALBUM_ARTISTS: usize = 5;
pub const GENRE_MIXES: usize = 4;
/// How many of the artists listened to are looked for in the playlists of the genres.
pub const GENRE_ARTISTS: usize = 20;
pub const GENRE_MIX_SIZE: usize = 50;
/// Below this, a playlist is not of the listener's taste.
const GENRE_KNOWN: usize = 3;
/// Marks the key of a genre's mix, the key of an artist's being its name.
const GENRE_KEY: &str = "genre:";
/// Below this, an artist was only tried.
const HABIT: usize = 2;
const GENRES_LAST: Duration = Duration::from_hours(7 * 24);
const ALBUMS_LAST: Duration = Duration::from_hours(7 * 24);
const MIX_LASTS: Duration = Duration::from_hours(24);

/// An artist the listener comes back to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtistHabit {
    pub name: String,
    /// None when no track of theirs told it.
    pub artist_id: Option<ArtistId>,
    /// Their most heard track.
    pub favourite: Track,
    /// How often they were liked or heard to the end.
    pub weight: usize,
}

/// The artists by how much of them is liked or heard to the end, most first.
pub fn habits(liked: &[Track], listens: &[Heard]) -> Vec<ArtistHabit> {
    let played = listens.iter().filter(|heard| was_played(heard));
    let mut artists: Vec<Tally> = Vec::new();
    let mut known: HashMap<String, usize> = HashMap::new();
    for track in played.map(|heard| &heard.track).chain(liked) {
        let name = main_artist(track);
        let index = *known.entry(name.to_lowercase()).or_insert_with(|| {
            artists.push(Tally::of(name));
            artists.len() - 1
        });
        artists[index].count(track);
    }
    artists.retain(|artist| artist.total >= HABIT);
    artists.sort_by_key(|artist| Reverse(artist.total));
    artists.into_iter().filter_map(Tally::into_habit).collect()
}

/// The first credited, or the one named.
fn main_artist(track: &Track) -> &str {
    track
        .credits
        .first()
        .map_or(&track.artist, |credit| &credit.name)
}

struct Tally {
    name: String,
    artist_id: Option<ArtistId>,
    total: usize,
    /// In the order first met, with how often.
    tracks: Vec<(Track, usize)>,
}

impl Tally {
    fn of(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            artist_id: None,
            total: 0,
            tracks: Vec::new(),
        }
    }

    fn count(&mut self, track: &Track) {
        self.total += 1;
        let told = track.credits.first().map(|credit| &credit.artist_id);
        let told = told.unwrap_or(&track.artist_id);
        self.artist_id = self.artist_id.take().or_else(|| told.clone());
        let id: &TrackId = track.id();
        match self.tracks.iter_mut().find(|(known, _)| known.id() == id) {
            Some((_, times)) => *times += 1,
            None => self.tracks.push((track.clone(), 1)),
        }
    }

    fn into_habit(self) -> Option<ArtistHabit> {
        let mut tracks = self.tracks;
        tracks.sort_by_key(|(_, times)| Reverse(*times));
        let (favourite, _) = tracks.into_iter().next()?;
        Some(ArtistHabit {
            name: self.name,
            artist_id: self.artist_id,
            favourite,
            weight: self.total,
        })
    }
}

/// Albums of each artist in turn, without the singles and those already known.
pub fn pick_albums<S: BuildHasher>(
    of_artists: Vec<Vec<Album>>,
    known: &HashSet<AlbumId, S>,
) -> Vec<Album> {
    let albums = of_artists
        .into_iter()
        .map(|albums| {
            albums
                .into_iter()
                .filter(|album| !album.is_single())
                .collect()
        })
        .collect();
    round_robin(albums, |album| &album.id, known, ALBUMS_KEPT)
}

/// The albums found for some artists, kept to be shown at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlbumSuggestions {
    pub artists: Vec<ArtistId>,
    pub made_at: SystemTime,
    pub albums: Vec<Album>,
}

impl AlbumSuggestions {
    /// The first ones still neither played nor saved.
    pub fn offered<S: BuildHasher>(&self, known: &HashSet<AlbumId, S>) -> Vec<Album> {
        let unknown = self
            .albums
            .iter()
            .filter(|album| !known.contains(&album.id));
        unknown.take(ALBUMS).cloned().collect()
    }

    /// Old, or made for others than the artists listened to now.
    pub fn is_stale(&self, artists: &[ArtistId], now: SystemTime) -> bool {
        let same = self.artists.len() == artists.len()
            && artists.iter().all(|artist| self.artists.contains(artist));
        !same || older_than(self.made_at, ALBUMS_LAST, now)
    }
}

/// What a mix is made around.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixSubject {
    Artist(String),
    Genre(String),
}

impl MixSubject {
    pub fn name(&self) -> &str {
        match self {
            Self::Artist(name) | Self::Genre(name) => name,
        }
    }

    /// What tells it apart, to be kept and read back.
    pub fn key(&self) -> String {
        match self {
            Self::Artist(name) => name.clone(),
            Self::Genre(name) => format!("{GENRE_KEY}{name}"),
        }
    }

    pub fn from_key(key: &str) -> Self {
        key.strip_prefix(GENRE_KEY).map_or_else(
            || Self::Artist(key.to_owned()),
            |name| Self::Genre(name.to_owned()),
        )
    }
}

/// A mix as it is offered, before its tracks are asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixOffer {
    pub subject: MixSubject,
    pub cover: Option<String>,
}

impl From<ArtistHabit> for MixOffer {
    fn from(habit: ArtistHabit) -> Self {
        Self {
            cover: habit.favourite.cover,
            subject: MixSubject::Artist(habit.name),
        }
    }
}

impl From<&GenrePlaylist> for MixOffer {
    fn from(playlist: &GenrePlaylist) -> Self {
        Self {
            subject: MixSubject::Genre(playlist.title.clone()),
            cover: None,
        }
    }
}

/// A playlist the catalog made for a genre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenrePlaylist {
    pub id: String,
    pub title: String,
    /// Those of the listener's who are in it.
    pub artists: Vec<String>,
}

/// The playlists with most of what is listened to, each bringing an artist the ones
/// before do not have.
pub fn pick_genres(mut found: Vec<GenrePlaylist>, habits: &[ArtistHabit]) -> Vec<GenrePlaylist> {
    let weights: HashMap<String, usize> = habits
        .iter()
        .map(|habit| (habit.name.to_lowercase(), habit.weight))
        .collect();
    let weight = |artist: &String| weights.get(artist).copied().unwrap_or_default();
    found.retain(|playlist| playlist.artists.len() >= GENRE_KNOWN);
    let mut covered: HashSet<String> = HashSet::new();
    let mut picked: Vec<GenrePlaylist> = Vec::new();
    while picked.len() < GENRE_MIXES {
        let news = |playlist: &GenrePlaylist| -> usize {
            let artists = playlist.artists.iter();
            artists
                .filter(|artist| !covered.contains(*artist))
                .map(weight)
                .sum()
        };
        let best = found
            .iter()
            .enumerate()
            .filter(|(_, playlist)| picked.iter().all(|other| other.title != playlist.title))
            .filter(|(_, playlist)| news(playlist) > 0)
            .max_by_key(|(index, playlist)| {
                let total: usize = playlist.artists.iter().map(weight).sum();
                (news(playlist), total, Reverse(*index))
            });
        let Some((index, _)) = best else { break };
        let playlist = found.remove(index);
        covered.extend(playlist.artists.iter().cloned());
        picked.push(playlist);
    }
    picked
}

/// The genres found for some artists, kept to be shown at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenreSuggestions {
    pub artists: Vec<String>,
    pub made_at: SystemTime,
    pub genres: Vec<GenrePlaylist>,
}

impl GenreSuggestions {
    /// Old, or made for others than the artists listened to now.
    pub fn is_stale(&self, artists: &[String], now: SystemTime) -> bool {
        let same = self.artists.len() == artists.len()
            && artists.iter().all(|artist| self.artists.contains(artist));
        !same || older_than(self.made_at, GENRES_LAST, now)
    }
}

/// The tracks of a mix that was opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptMix {
    pub subject: MixSubject,
    /// That of the track the mix was made from.
    pub seed_cover: Option<String>,
    pub made_at: SystemTime,
    pub tracks: Vec<Track>,
}

impl KeptMix {
    /// What the mix is shown with, on Home, on its page and once kept.
    pub fn cover(&self) -> Option<&str> {
        let first = || self.tracks.first()?.cover.as_deref();
        self.seed_cover.as_deref().or_else(first)
    }

    pub fn is_fresh(&self, now: SystemTime) -> bool {
        !older_than(self.made_at, MIX_LASTS, now)
    }
}

/// A date ahead of the clock is not trusted.
fn older_than(made_at: SystemTime, limit: Duration, now: SystemTime) -> bool {
    now.duration_since(made_at).map_or(true, |age| age > limit)
}
