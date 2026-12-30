use orpheus_domain::{Lyrics, LyricsCandidate, LyricsError, LyricsSource, Track};

/// A source asked only when the first one has nothing to show for a track.
#[derive(Clone)]
pub struct FallbackLyrics<A, B> {
    first: A,
    second: B,
}

impl<A: LyricsSource, B: LyricsSource> FallbackLyrics<A, B> {
    pub fn new(first: A, second: B) -> Self {
        Self { first, second }
    }
}

impl<A: LyricsSource, B: LyricsSource> LyricsSource for FallbackLyrics<A, B> {
    /// A failure is only told when the other source cannot make up for it.
    fn candidates(&self, track: &Track) -> Result<Vec<LyricsCandidate>, LyricsError> {
        let first = self.first.candidates(track);
        if let Ok(found) = &first
            && Lyrics::choose(track, found.clone()).is_some()
        {
            return first;
        }
        match self.second.candidates(track) {
            Ok(second) if !second.is_empty() => Ok(second),
            Ok(_) => first,
            Err(error) => {
                log::info!("second lyrics source failed: {error}");
                first
            }
        }
    }
}
