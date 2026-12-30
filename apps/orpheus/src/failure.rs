use std::fmt::Display;

use orpheus_application::Problem;
use orpheus_domain::{AlbumId, ArtistId, PlaylistId, TrackId};
use serde::Serialize;

/// What the page is told of a failure: `code` picks its words, `detail` is for its console.
#[derive(Clone, Serialize)]
pub struct Failure {
    code: &'static str,
    detail: String,
}

impl Failure {
    /// Every failure told to the page goes through here, and so into the log.
    pub fn new(problem: Problem, detail: impl Into<String>) -> Self {
        let (code, detail) = (problem.code(), detail.into());
        log::warn!("{code}: {detail}");
        Self { code, detail }
    }

    pub fn of<E: Display>(error: E) -> Self
    where
        Problem: for<'a> From<&'a E>,
    {
        Self::new(Problem::from(&error), error.to_string())
    }
}

// An identifier the page sends names nothing once what it stood for is gone.

pub fn track_id(id: &str) -> Result<TrackId, Failure> {
    TrackId::parse(id).ok_or_else(|| unnamed("track"))
}

pub fn playlist_id(id: String) -> Result<PlaylistId, Failure> {
    PlaylistId::new(id).ok_or_else(|| unnamed("playlist"))
}

pub fn artist_id(id: String) -> Result<ArtistId, Failure> {
    ArtistId::new(id).ok_or_else(|| unnamed("artist"))
}

pub fn album_id(id: String) -> Result<AlbumId, Failure> {
    AlbumId::new(id).ok_or_else(|| unnamed("album"))
}

fn unnamed(kind: &str) -> Failure {
    Failure::new(Problem::Gone, format!("this names no {kind}"))
}

#[cfg(test)]
mod tests;
