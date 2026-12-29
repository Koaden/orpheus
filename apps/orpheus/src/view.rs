use std::collections::BTreeSet;

use orpheus_application::Origin;
use orpheus_domain::{Repeat, Track};
use serde::{Deserialize, Serialize};

use crate::platform::{self, Session};

/// What the page shows.
#[derive(Clone, PartialEq, Serialize)]
pub struct View {
    results: Vec<TrackView>,
    queue: Vec<TrackView>,
    /// Position of the current track in the queue.
    position: usize,
    /// How many of the tracks after it were added by hand.
    added: usize,
    now: Option<TrackView>,
    /// The track the next button leads to, unknown until the radio has answered.
    following: Option<TrackView>,
    can_skip: bool,
    shuffle: bool,
    repeat: RepeatMode,
    /// The search the queue was started from.
    source: Option<OriginView>,
    /// The tracks kept in a playlist, sorted so that equal views compare equal.
    saved: BTreeSet<String>,
    downloaded: BTreeSet<String>,
    /// None where the device sets the volume.
    volume: Option<u8>,
}

/// The domain's `Repeat`, as the page says it.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl From<Repeat> for RepeatMode {
    fn from(repeat: Repeat) -> Self {
        match repeat {
            Repeat::Off => Self::Off,
            Repeat::All => Self::All,
            Repeat::One => Self::One,
        }
    }
}

impl From<RepeatMode> for Repeat {
    fn from(mode: RepeatMode) -> Self {
        match mode {
            RepeatMode::Off => Self::Off,
            RepeatMode::All => Self::All,
            RepeatMode::One => Self::One,
        }
    }
}

#[derive(Clone, PartialEq, Serialize)]
pub struct TrackView {
    id: String,
    title: String,
    artist: String,
    seconds: Option<u64>,
    cover: Option<String>,
}

impl From<&Session> for View {
    fn from(session: &Session) -> Self {
        Self {
            results: session.results().iter().map(TrackView::from).collect(),
            queue: session.queue().tracks().map(TrackView::from).collect(),
            position: session.queue().position(),
            added: session.queue().added_count(),
            now: session.play_track.current().map(TrackView::from),
            following: session.queue().following().map(TrackView::from),
            can_skip: session.queue().can_skip(),
            shuffle: session.queue().is_shuffled(),
            repeat: session.queue().repeat().into(),
            source: session.source().map(OriginView::from),
            // Nothing marked as saved is better than no view at all.
            saved: session
                .playlists
                .saved()
                .unwrap_or_default()
                .iter()
                .map(ToString::to_string)
                .collect(),
            downloaded: session
                .downloads()
                .unwrap_or_default()
                .iter()
                .map(|track| track.id.to_string())
                .collect(),
            volume: platform::volume(session),
        }
    }
}

impl From<&Track> for TrackView {
    fn from(track: &Track) -> Self {
        Self {
            id: track.id.to_string(),
            title: track.title.clone(),
            artist: track.artist.clone(),
            seconds: track.duration.map(|duration| duration.as_secs()),
            cover: track.cover.clone(),
        }
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(tag = "kind", content = "name", rename_all = "snake_case")]
pub enum OriginView {
    Search(String),
    /// No name for the liked songs.
    Playlist(Option<String>),
    Downloads,
}

impl From<&Origin> for OriginView {
    fn from(origin: &Origin) -> Self {
        match origin {
            Origin::Search(query) => Self::Search(query.clone()),
            Origin::Downloads => Self::Downloads,
            Origin::Playlist(name) => {
                Self::Playlist(name.as_ref().map(|name| name.as_str().to_owned()))
            }
        }
    }
}

#[derive(Serialize)]
pub struct PlaylistView {
    pub id: String,
    /// None for the liked songs.
    pub name: Option<String>,
    pub size: usize,
    pub cover: Option<String>,
    /// Whether the track asked about is in it.
    pub holds: bool,
    /// Whether every track of it is on the device.
    pub downloaded: bool,
}
