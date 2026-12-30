use orpheus_domain::{DownloadLibrary, Lyrics, LyricsError, LyricsLibrary, LyricsSource, Track};

/// The lyrics of a track, those of a downloaded one being kept to read offline.
#[derive(Clone)]
pub struct ReadLyrics<S, L> {
    source: S,
    library: L,
}

impl<S: LyricsSource, L: LyricsLibrary + DownloadLibrary> ReadLyrics<S, L> {
    pub fn new(source: S, library: L) -> Self {
        Self { source, library }
    }

    /// None when there are none to be found. A library that fails is no reason not to
    /// ask the source.
    pub fn read(&mut self, track: &Track) -> Result<Option<Lyrics>, LyricsError> {
        let kept = self.library.lyrics(track.id()).unwrap_or_else(|error| {
            log::warn!("kept lyrics not read: {error}");
            None
        });
        // Words alone are asked about again, as their timing may be found by now.
        if matches!(kept, Some(Lyrics::Synced(_) | Lyrics::Instrumental)) {
            return Ok(kept);
        }
        let found = match self.source.candidates(track) {
            Ok(candidates) => Lyrics::choose(track, candidates),
            Err(error) => return kept.map(Some).ok_or(error),
        };
        if let Some(lyrics) = &found
            && let Ok(Some(_)) = self.library.downloaded_file(track.id())
        {
            // Not kept, they are only asked for again.
            if let Err(error) = self.library.keep_lyrics(track.id(), lyrics) {
                log::warn!("lyrics not kept: {error}");
            }
        }
        Ok(found.or(kept))
    }
}
