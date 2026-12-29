use std::time::Duration;

use orpheus_domain::{SyncedLyrics, TrackId};

/// The synced lyrics last asked for, to tell which of their lines is being sung.
#[derive(Default)]
pub struct FollowedLyrics {
    track: Option<TrackId>,
    lyrics: Option<SyncedLyrics>,
}

impl FollowedLyrics {
    pub fn ask(&mut self, track: &TrackId) {
        *self = Self {
            track: Some(track.clone()),
            lyrics: None,
        };
    }

    /// A slow answer about a former track does not replace those of the last one.
    pub fn answer(&mut self, track: &TrackId, lyrics: &SyncedLyrics) {
        if self.track.as_ref() == Some(track) {
            self.lyrics = Some(lyrics.clone());
        }
    }

    pub fn line(&self, track: &TrackId, position: Duration) -> Option<usize> {
        if self.track.as_ref() != Some(track) {
            return None;
        }
        self.lyrics.as_ref()?.line_at(position)
    }
}
