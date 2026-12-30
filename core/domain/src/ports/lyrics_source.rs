use crate::{LyricsCandidate, LyricsError, Track};

/// Where lyrics come from.
pub trait LyricsSource {
    /// Empty when it knows nothing of the track.
    fn candidates(&self, track: &Track) -> Result<Vec<LyricsCandidate>, LyricsError>;
}
