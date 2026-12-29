use orpheus_domain::{DownloadLibrary, LyricsLibrary, LyricsSource, Track, TrackFiles, TrackId};

use crate::read_lyrics::ReadLyrics;

pub use error::DownloadTracksError;

mod error;

/// Keeps tracks on the device, to hear them without the network.
#[derive(Clone)]
pub struct DownloadTracks<F, S, L> {
    files: F,
    lyrics: ReadLyrics<S, L>,
    library: L,
}

impl<F, S, L> DownloadTracks<F, S, L>
where
    F: TrackFiles,
    S: LyricsSource,
    L: DownloadLibrary + LyricsLibrary + Clone,
{
    pub fn new(files: F, source: S, library: L) -> Self {
        Self {
            files,
            lyrics: ReadLyrics::new(source, library.clone()),
            library,
        }
    }

    /// A track already downloaded is left as it is.
    pub fn download(&mut self, track: &Track) -> Result<(), DownloadTracksError> {
        if self.library.downloaded_file(track.id())?.is_none() {
            let file = self.files.fetch(track)?;
            self.library.keep_download(track, &file)?;
        }
        Ok(())
    }

    /// Asked apart from the download, which is done with or without them.
    pub fn keep_lyrics(&mut self, track: &Track) {
        // Not found now, they are asked for again when read.
        let _ = self.lyrics.read(track);
    }

    pub fn remove(&mut self, track: &TrackId) -> Result<(), DownloadTracksError> {
        if let Some(file) = self.library.downloaded_file(track)? {
            self.files.delete(&file)?;
        }
        self.library.forget_download(track)?;
        Ok(self.library.forget_lyrics(track)?)
    }
}
