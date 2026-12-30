use std::fmt;

use crate::PlaylistError;

/// Chosen by whoever keeps the playlists, except for the one every listener has.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlaylistId(String);

const LIKED: &str = "liked";

impl PlaylistId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The playlist the quick add button fills. It is always there.
    pub fn liked() -> Self {
        Self::new(LIKED)
    }

    pub fn is_liked(&self) -> bool {
        self.0 == LIKED
    }
}

impl fmt::Display for PlaylistId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Never blank, and without surrounding spaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistName(String);

impl PlaylistName {
    pub fn new(name: &str) -> Result<Self, PlaylistError> {
        match name.trim() {
            "" => Err(PlaylistError::BlankName),
            trimmed => Ok(Self(trimmed.to_owned())),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A playlist as it is listed, without its tracks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    pub id: PlaylistId,
    /// None for the liked songs, which each interface names.
    pub name: Option<PlaylistName>,
    pub size: usize,
    /// The cover of its first track.
    pub cover: Option<String>,
}
