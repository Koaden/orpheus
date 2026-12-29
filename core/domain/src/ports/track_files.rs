use std::path::{Path, PathBuf};

use crate::{DownloadError, Track};

/// The audio files kept on the device.
pub trait TrackFiles {
    /// Downloads the audio of a track and says where it is.
    fn fetch(&self, track: &Track) -> Result<PathBuf, DownloadError>;

    /// A file already gone is no failure.
    fn delete(&self, file: &Path) -> Result<(), DownloadError>;
}
