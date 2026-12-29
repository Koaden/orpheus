//! What a track's title tells about the song: its name, and which version of it this is.

use std::collections::BTreeSet;

use super::Track;

const DASHES: [&str; 3] = [" - ", " \u{2013} ", " \u{2014} "];
/// What follows "live" when it names a concert rather than being part of a song's name.
const PLACING: [&str; 6] = ["at", "from", "in", "version", "au", "à"];

/// What a recording does differently from the original. None of it for the original.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Version(BTreeSet<Change>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Change {
    Live,
    Acoustic,
    Remix,
    Cover,
    Demo,
    Tempo,
}

impl Version {
    /// Read in what a title adds to the name of the song: brackets, what follows a dash.
    pub fn of(title: &str) -> Self {
        let title = title.to_lowercase();
        let (name, mut additions) = bracketed(&title);
        additions.extend(sections(&name).skip(1).filter(|part| qualifies(part)));
        let words = words(&name);
        if words
            .windows(2)
            .any(|pair| pair[0] == "live" && ["at", "from"].contains(&pair[1]))
        {
            additions.push("live".into());
        }
        Self(additions.iter().flat_map(|part| changes(part)).collect())
    }

    /// The version of a song found on an album, which may be the only one to say that it
    /// was played live.
    pub fn on_album(title: &str, album: &str) -> Self {
        let mut version = Self::of(title);
        let album = Self::of(album).0.into_iter();
        version
            .0
            .extend(album.filter(|change| matches!(change, Change::Live | Change::Acoustic)));
        version
    }
}

/// A name a song may be known by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SongName {
    pub title: String,
    pub artist: String,
}

impl SongName {
    /// The names to look a track up by, the one it shows first, then what is left once a
    /// video's additions are removed.
    pub fn of(track: &Track) -> Vec<Self> {
        // A song is known by one artist, not by all of those who made it.
        let artist = track
            .credits
            .first()
            .map_or(&track.artist, |credit| &credit.name);
        let named = |title: &str, artist: &str| Self {
            title: title.to_owned(),
            artist: artist.to_owned(),
        };
        let mut names = vec![named(&track.title, artist)];
        let (bare, _) = bracketed(&track.title);
        let mut parts: Vec<String> = sections(&bare)
            .enumerate()
            .filter(|(position, part)| *position == 0 || !qualifies(&part.to_lowercase()))
            .map(|(_, part)| part)
            .collect();
        parts.retain(|part| !part.is_empty());
        match parts.as_slice() {
            [first, second, ..] if first.eq_ignore_ascii_case(artist) => {
                names.push(named(second, artist));
            }
            // A video is mostly uploaded by someone else than who it names.
            [first, second] => {
                names.push(named(&parts.join(" - "), artist));
                names.push(named(second, first));
            }
            [only] => names.push(named(only, artist)),
            _ => {}
        }
        names.dedup();
        names
    }
}

/// The title without its brackets, and what was in them.
fn bracketed(title: &str) -> (String, Vec<String>) {
    let (mut name, mut inside) = (String::new(), Vec::<String>::new());
    let mut depth = 0_usize;
    for character in title.chars() {
        match character {
            '(' | '[' => {
                if depth == 0 {
                    inside.push(String::new());
                }
                depth += 1;
            }
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => name.push(character),
            _ => {
                if let Some(part) = inside.last_mut() {
                    part.push(character);
                }
            }
        }
    }
    (name, inside)
}

/// The parts of a title separated by a dash or a bar.
fn sections(name: &str) -> impl Iterator<Item = String> {
    let mut name = name.replace(" | ", " - ");
    for dash in DASHES {
        name = name.replace(dash, " - ");
    }
    let parts: Vec<String> = name
        .split(" - ")
        .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    parts.into_iter()
}

/// Whether a part following a dash describes the recording rather than naming a song.
fn qualifies(part: &str) -> bool {
    let words = words(part);
    let Some((first, last)) = words.first().zip(words.last()) else {
        return false;
    };
    let opens =
        !changes(first).is_empty() && words.get(1).is_none_or(|next| PLACING.contains(next));
    let closes = !changes(last).is_empty()
        || [
            "version",
            "edit",
            "video",
            "audio",
            "remastered",
            "remaster",
        ]
        .contains(last)
        || words.iter().any(|word| word.starts_with("remaster"));
    opens || closes
}

fn words(part: &str) -> Vec<&str> {
    part.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect()
}

fn changes(part: &str) -> Vec<Change> {
    let words = words(part);
    let sped_up = words.windows(2).any(|pair| pair == ["sped", "up"]);
    let concert = words.windows(2).any(|pair| pair == ["en", "concert"]);
    let single = words.iter().filter_map(|word| match *word {
        "live" => Some(Change::Live),
        "acoustic" | "acoustique" | "unplugged" => Some(Change::Acoustic),
        "remix" => Some(Change::Remix),
        "cover" => Some(Change::Cover),
        "demo" => Some(Change::Demo),
        "slowed" | "nightcore" => Some(Change::Tempo),
        _ => None,
    });
    single
        .chain(sped_up.then_some(Change::Tempo))
        .chain(concert.then_some(Change::Live))
        .collect()
}
