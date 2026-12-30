use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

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
    /// How many times everything was removed, known to every clone.
    removals: Arc<AtomicU64>,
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
            removals: Arc::default(),
        }
    }

    /// A track already downloaded is left as it is. Stops once everything is removed.
    pub fn download(
        &mut self,
        tracks: &[Track],
        mut moved: impl FnMut(&Track),
    ) -> Result<(), DownloadTracksError> {
        let asked = self.removals();
        for track in tracks {
            if self.removals() != asked {
                return Ok(());
            }
            if self.library.downloaded_file(track.id())?.is_none() {
                let file = self.files.fetch(track)?;
                self.keep_unless_removed(track, &file, asked)?;
                moved(track);
            }
        }
        // After all of them, so that none waits for the lyrics of another.
        for track in tracks {
            if self.removals() != asked {
                break;
            }
            // Not found now, they are asked for again when read.
            if let Err(error) = self.lyrics.read(track) {
                log::info!("no lyrics yet for {}: {error}", track.title);
            }
        }
        Ok(())
    }

    fn keep_unless_removed(
        &mut self,
        track: &Track,
        file: &Path,
        asked: u64,
    ) -> Result<(), DownloadTracksError> {
        if self.removals() == asked {
            self.library.keep_download(track, file)?;
        } else {
            self.files.delete(file)?;
        }
        Ok(())
    }

    fn removals(&self) -> u64 {
        self.removals.load(Ordering::SeqCst)
    }

    /// The bytes the downloads take on the device.
    pub fn size(&self) -> Result<u64, DownloadTracksError> {
        let mut bytes = 0;
        for track in self.library.downloads()? {
            if let Some(file) = self.library.downloaded_file(track.id())? {
                bytes += self.files.size(&file)?;
            }
        }
        Ok(bytes)
    }

    /// The downloads under way are stopped too.
    pub fn remove_all(&mut self, mut moved: impl FnMut(&Track)) -> Result<(), DownloadTracksError> {
        self.removals.fetch_add(1, Ordering::SeqCst);
        for track in self.library.downloads()? {
            self.remove(track.id())?;
            moved(&track);
        }
        Ok(())
    }

    pub fn remove(&mut self, track: &TrackId) -> Result<(), DownloadTracksError> {
        if let Some(file) = self.library.downloaded_file(track)? {
            self.files.delete(&file)?;
        }
        self.library.forget_download(track)?;
        Ok(self.library.forget_lyrics(track)?)
    }
}
