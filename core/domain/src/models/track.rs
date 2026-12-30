use std::fmt;
use std::time::Duration;

use super::{AlbumId, ArtistId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    YouTube { video_id: String },
}

/// Derived from the first source of a track, so that two devices adding the same one agree.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrackId(String);

impl TrackId {
    /// The identifier as it was written out, None when no track can have it.
    pub fn parse(id: &str) -> Option<Self> {
        let video_id = id.strip_prefix("youtube:")?;
        (!video_id.trim().is_empty()).then(|| Self(id.to_owned()))
    }

    fn from_source(source: &Source) -> Self {
        match source {
            Source::YouTube { video_id } => Self(format!("youtube:{video_id}")),
        }
    }
}

impl fmt::Display for TrackId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// Private, as the source is: one is derived from the other.
    id: TrackId,
    pub title: String,
    pub artist: String,
    pub duration: Option<Duration>,
    source: Source,
    /// The address of the picture that stands for it.
    pub cover: Option<String>,
    /// Unknown when the source does not tell, as in a radio.
    pub artist_id: Option<ArtistId>,
    /// Who made it, one by one. Empty when the source only tells them as one name.
    pub credits: Vec<Credit>,
    pub album: Option<AlbumId>,
}

/// One of those who made a track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit {
    pub name: String,
    pub artist_id: Option<ArtistId>,
}

impl Track {
    pub fn new(
        title: impl Into<String>,
        artist: impl Into<String>,
        duration: Option<Duration>,
        source: Source,
    ) -> Self {
        Self {
            id: TrackId::from_source(&source),
            title: title.into(),
            artist: artist.into(),
            duration,
            source,
            cover: None,
            artist_id: None,
            credits: Vec::new(),
            album: None,
        }
    }

    pub fn id(&self) -> &TrackId {
        &self.id
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    pub fn with_cover(self, cover: impl Into<String>) -> Self {
        Self {
            cover: Some(cover.into()),
            ..self
        }
    }

    pub fn with_artist(self, artist_id: ArtistId) -> Self {
        Self {
            artist_id: Some(artist_id),
            ..self
        }
    }

    pub fn with_credits(self, credits: Vec<Credit>) -> Self {
        Self { credits, ..self }
    }

    pub fn with_album(self, album: AlbumId) -> Self {
        Self {
            album: Some(album),
            ..self
        }
    }

    /// The closest position to the wanted one that the track has.
    pub fn reachable_position(&self, wanted: Duration) -> Duration {
        wanted.min(self.duration.unwrap_or(Duration::MAX))
    }
}
