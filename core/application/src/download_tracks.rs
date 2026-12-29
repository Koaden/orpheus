use orpheus_domain::{DownloadLibrary, Track, TrackFiles, TrackId};

pub use error::DownloadTracksError;

mod error;

/// Keeps tracks on the device, to hear them without the network.
#[derive(Clone)]
pub struct DownloadTracks<F, L> {
    files: F,
    library: L,
}

impl<F: TrackFiles, L: DownloadLibrary> DownloadTracks<F, L> {
    pub fn new(files: F, library: L) -> Self {
        Self { files, library }
    }

    /// A track already downloaded is left as it is.
    pub fn download(&mut self, track: &Track) -> Result<(), DownloadTracksError> {
        if self.library.downloaded_file(track.id())?.is_none() {
            let file = self.files.fetch(track)?;
            self.library.keep_download(track, &file)?;
        }
        Ok(())
    }

    pub fn remove(&mut self, track: &TrackId) -> Result<(), DownloadTracksError> {
        if let Some(file) = self.library.downloaded_file(track)? {
            self.files.delete(&file)?;
        }
        Ok(self.library.forget_download(track)?)
    }
}
