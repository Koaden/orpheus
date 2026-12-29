use std::path::Path;

use orpheus_application::ReadLyrics;
use orpheus_domain::{
    DownloadLibrary, LibraryError, Lyrics, LyricsError, LyricsLibrary, PlainLyrics, SyncedLyrics,
};
use orpheus_tests::track;

use crate::fakes::{FixedLyrics, MemoryDownloads};

#[test]
fn keeps_nothing_of_a_track_that_is_not_downloaded() -> Result<(), LyricsError> {
    let source = FixedLyrics::singing("la la");
    let mut reader = ReadLyrics::new(source.clone(), MemoryDownloads::default());

    reader.read(&track("a"))?;
    reader.read(&track("a"))?;

    assert_eq!(2, *source.asked.borrow());
    Ok(())
}

#[test]
fn asks_once_for_the_timing_of_a_download() -> Result<(), Box<dyn std::error::Error>> {
    let mut library = MemoryDownloads::default();
    library.keep_download(&track("a"), Path::new("a.webm"))?;
    let lines = SyncedLyrics::parse("[00:01.00] one").expect("a test writes its lyrics");
    library.keep_lyrics(track("a").id(), &Lyrics::Synced(lines.clone()))?;
    let source = FixedLyrics::singing("la la");
    let mut reader = ReadLyrics::new(source.clone(), library);

    assert_eq!(Some(Lyrics::Synced(lines)), reader.read(&track("a"))?);
    assert_eq!(0, *source.asked.borrow());
    Ok(())
}

#[test]
fn keeps_no_answer_that_found_nothing() -> Result<(), LibraryError> {
    let mut library = MemoryDownloads::default();
    library.keep_download(&track("a"), Path::new("a.webm"))?;
    let mut reader = ReadLyrics::new(FixedLyrics::default(), library.clone());

    let found = reader.read(&track("a"));

    assert_eq!(Ok(None), found);
    assert!(library.lyrics(track("a").id())?.is_none());
    Ok(())
}

#[test]
fn says_when_the_source_fails() {
    let source = FixedLyrics {
        down: true,
        ..FixedLyrics::default()
    };
    let mut reader = ReadLyrics::new(source, MemoryDownloads::default());

    assert!(reader.read(&track("a")).is_err());
}

#[test]
fn asks_again_about_words_kept_without_timing() -> Result<(), Box<dyn std::error::Error>> {
    let mut library = MemoryDownloads::default();
    library.keep_download(&track("a"), Path::new("a.webm"))?;
    let source = FixedLyrics::singing("la la");
    let mut reader = ReadLyrics::new(source.clone(), library.clone());

    reader.read(&track("a"))?;
    reader.read(&track("a"))?;

    assert_eq!(2, *source.asked.borrow());
    Ok(())
}

#[test]
fn shows_the_kept_words_when_the_source_fails() -> Result<(), Box<dyn std::error::Error>> {
    let mut library = MemoryDownloads::default();
    let words = PlainLyrics::new("la la").map(Lyrics::Plain);
    library.keep_lyrics(
        track("a").id(),
        words.as_ref().expect("a test writes its lyrics"),
    )?;
    let source = FixedLyrics {
        down: true,
        ..FixedLyrics::default()
    };
    let mut reader = ReadLyrics::new(source, library);

    assert_eq!(words, reader.read(&track("a"))?);
    Ok(())
}
