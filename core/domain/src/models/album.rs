use std::fmt;
use std::time::Duration;

use super::{ArtistId, Track};

/// The catalog's own identifier of an album.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlbumId(String);

impl AlbumId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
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
