use std::fmt;
use std::time::Duration;

use super::{ArtistId, Track};

/// The catalog's own identifier of an album.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlbumId(String);

impl AlbumId {
    /// None for a blank one, which names nothing.
    pub fn new(id: impl Into<String>) -> Option<Self> {
        let id = id.into();
        (!id.trim().is_empty()).then_some(Self(id))
    }
}

impl fmt::Display for AlbumId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Album {
    pub id: AlbumId,
    pub title: String,
    pub artist: String,
    /// As the catalog words it: "Album", "EP" or "Single".
    pub kind: String,
    pub year: Option<String>,
    pub cover: Option<String>,
}

impl Album {
    #[must_use]
    pub fn is_single(&self) -> bool {
        self.kind == "Single"
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlbumPage {
    pub album: Album,
    pub artist_id: Option<ArtistId>,
    pub tracks: Vec<Track>,
}

impl AlbumPage {
    /// None when a track does not tell its own: a partial sum would mislead.
    pub fn duration(&self) -> Option<Duration> {
        self.tracks.iter().map(|track| track.duration).sum()
    }
}
