use crate::{LibraryError, Lyrics, TrackId};

/// The lyrics kept with the downloads, to read them without the network.
pub trait LyricsLibrary {
    /// None when none were kept for the track.
    fn lyrics(&self, track: &TrackId) -> Result<Option<Lyrics>, LibraryError>;

    fn keep_lyrics(&mut self, track: &TrackId, lyrics: &Lyrics) -> Result<(), LibraryError>;

    fn forget_lyrics(&mut self, track: &TrackId) -> Result<(), LibraryError>;
}
