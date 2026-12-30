use std::fmt;

use super::{Album, Track};

/// The catalog's own identifier of an artist.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArtistId(String);

impl ArtistId {
    /// None for a blank one, which names nothing.
    pub fn new(id: impl Into<String>) -> Option<Self> {
        let id = id.into();
        (!id.trim().is_empty()).then_some(Self(id))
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
