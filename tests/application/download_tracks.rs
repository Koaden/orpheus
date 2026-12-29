use std::path::PathBuf;

use orpheus_application::{DownloadTracks, DownloadTracksError};
use orpheus_domain::{DownloadLibrary, LibraryError};
use orpheus_tests::track;

use crate::fakes::{MemoryDownloads, RecordingFiles};

#[test]
fn downloads_a_track_once() -> Result<(), DownloadTracksError> {
    let files = RecordingFiles::default();
    let library = MemoryDownloads::default();
    let mut downloads = DownloadTracks::new(files.clone(), library.clone());

    downloads.download(&track("a"))?;
    downloads.download(&track("a"))?;

    assert_eq!(vec!["youtube:a"], *files.fetched.borrow());
    assert_eq!(vec![track("a")], library.downloads()?);
    Ok(())
}

#[test]
fn keeps_nothing_of_a_failed_download() -> Result<(), LibraryError> {
    let library = MemoryDownloads::default();
    let mut downloads = DownloadTracks::new(RecordingFiles::default(), library.clone());

    let failed = downloads.download(&track("broken"));

    assert!(matches!(failed, Err(DownloadTracksError::Download(_))));
    assert!(library.downloads()?.is_empty());
    Ok(())
}

#[test]
fn deletes_the_file_of_a_removed_download() -> Result<(), DownloadTracksError> {
    let files = RecordingFiles::default();
    let library = MemoryDownloads::default();
    let mut downloads = DownloadTracks::new(files.clone(), library.clone());
    downloads.download(&track("a"))?;

    downloads.remove(track("a").id())?;

    assert_eq!(vec![PathBuf::from("a.webm")], *files.deleted.borrow());
    assert!(library.downloads()?.is_empty());
    Ok(())
}
