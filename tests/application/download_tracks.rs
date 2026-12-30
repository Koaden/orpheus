use std::path::PathBuf;

use orpheus_application::{DownloadTracks, DownloadTracksError};
use orpheus_domain::{DownloadLibrary, LibraryError, LyricsLibrary};
use orpheus_tests::track;

use crate::fakes::{FixedLyrics, MemoryDownloads, RecordingFiles};

#[test]
fn downloads_a_track_once() -> Result<(), DownloadTracksError> {
    let files = RecordingFiles::default();
    let library = MemoryDownloads::default();
    let mut downloads = DownloadTracks::new(files.clone(), FixedLyrics::default(), library.clone());

    downloads.download(&[track("a")], |_| {})?;
    downloads.download(&[track("a")], |_| {})?;

    assert_eq!(vec!["youtube:a"], *files.fetched.borrow());
    assert_eq!(vec![track("a")], library.downloads()?);
    Ok(())
}

#[test]
fn keeps_nothing_of_a_failed_download() -> Result<(), LibraryError> {
    let library = MemoryDownloads::default();
    let mut downloads = DownloadTracks::new(
        RecordingFiles::default(),
        FixedLyrics::default(),
        library.clone(),
    );

    let failed = downloads.download(&[track("broken")], |_| {});

    assert!(matches!(failed, Err(DownloadTracksError::Download(_))));
    assert!(library.downloads()?.is_empty());
    Ok(())
}

#[test]
fn adds_up_the_size_of_the_downloads() -> Result<(), DownloadTracksError> {
    let mut downloads = DownloadTracks::new(
        RecordingFiles::default(),
        FixedLyrics::default(),
        MemoryDownloads::default(),
    );
    downloads.download(&[track("a")], |_| {})?;
    downloads.download(&[track("bb")], |_| {})?;

    assert_eq!(("a.webm".len() + "bb.webm".len()) as u64, downloads.size()?);
    Ok(())
}

#[test]
fn deletes_the_file_of_a_removed_download() -> Result<(), DownloadTracksError> {
    let files = RecordingFiles::default();
    let library = MemoryDownloads::default();
    let mut downloads = DownloadTracks::new(files.clone(), FixedLyrics::default(), library.clone());
    downloads.download(&[track("a")], |_| {})?;

    downloads.remove(track("a").id())?;

    assert_eq!(vec![PathBuf::from("a.webm")], *files.deleted.borrow());
    assert!(library.downloads()?.is_empty());
    Ok(())
}

#[test]
fn keeps_the_lyrics_of_a_download_until_it_is_removed() -> Result<(), DownloadTracksError> {
    let library = MemoryDownloads::default();
    let source = FixedLyrics::singing("la la");
    let mut downloads = DownloadTracks::new(RecordingFiles::default(), source, library.clone());

    downloads.download(&[track("a")], |_| {})?;
    let kept = library.lyrics(track("a").id())?;
    downloads.remove(track("a").id())?;

    assert!(kept.is_some());
    assert!(library.lyrics(track("a").id())?.is_none());
    Ok(())
}

#[test]
fn downloads_a_track_whose_lyrics_cannot_be_fetched() -> Result<(), DownloadTracksError> {
    let library = MemoryDownloads::default();
    let source = FixedLyrics {
        down: true,
        ..FixedLyrics::default()
    };
    let mut downloads = DownloadTracks::new(RecordingFiles::default(), source, library.clone());

    downloads.download(&[track("a")], |_| {})?;

    assert_eq!(vec![track("a")], library.downloads()?);
    assert!(library.lyrics(track("a").id())?.is_none());
    Ok(())
}

#[test]
fn removes_every_download() -> Result<(), DownloadTracksError> {
    let files = RecordingFiles::default();
    let library = MemoryDownloads::default();
    let mut downloads = DownloadTracks::new(files.clone(), FixedLyrics::default(), library.clone());
    downloads.download(&[track("a"), track("b")], |_| {})?;

    downloads.remove_all(|_| {})?;

    assert_eq!(2, files.deleted.borrow().len());
    assert!(library.downloads()?.is_empty());
    Ok(())
}

#[test]
fn drops_the_downloads_under_way_when_all_are_removed() -> Result<(), DownloadTracksError> {
    let files = RecordingFiles::default();
    let library = MemoryDownloads::default();
    let mut downloads = DownloadTracks::new(files.clone(), FixedLyrics::default(), library.clone());
    let mut elsewhere = downloads.clone();
    *files.during_fetch.borrow_mut() = Some(Box::new(move || {
        assert!(elsewhere.remove_all(|_| {}).is_ok());
    }));

    downloads.download(&[track("a"), track("b")], |_| {})?;

    assert_eq!(vec!["youtube:a"], *files.fetched.borrow());
    assert_eq!(vec![PathBuf::from("a.webm")], *files.deleted.borrow());
    assert!(library.downloads()?.is_empty());
    Ok(())
}
