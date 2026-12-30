use std::fmt;

use super::{Album, Track};

/// The catalog's own identifier of an artist.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArtistId(String);

impl ArtistId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl fmt::Display for ArtistId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artist {
    pub id: ArtistId,
    pub name: String,
    pub cover: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtistPage {
    pub artist: Artist,
    /// Unknown when the catalog did not tell them all.
    pub album_count: Option<u32>,
    /// The popular ones.
    pub tracks: Vec<Track>,
    pub albums: Vec<Album>,
}
