use std::path::{Path, PathBuf};

use crate::{LibraryError, Track, TrackId};

/// Which tracks are downloaded. Downloads stay on their device.
pub trait DownloadLibrary {
    /// The most recent first.
    fn downloads(&self) -> Result<Vec<Track>, LibraryError>;

    /// None when the track is not downloaded, or its file has disappeared.
    fn downloaded_file(&self, track: &TrackId) -> Result<Option<PathBuf>, LibraryError>;

    fn keep_download(&mut self, track: &Track, file: &Path) -> Result<(), LibraryError>;

    fn forget_download(&mut self, track: &TrackId) -> Result<(), LibraryError>;
}
