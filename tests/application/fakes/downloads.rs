use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use orpheus_domain::{
    DownloadError, DownloadLibrary, LibraryError, Lyrics, LyricsLibrary, Track, TrackFiles, TrackId,
};

/// Shared between threads, as a resolver reads it too.
#[derive(Clone, Default)]
pub struct MemoryDownloads {
    files: Arc<Mutex<Vec<(Track, PathBuf)>>>,
    lyrics: Arc<Mutex<Vec<(TrackId, Lyrics)>>>,
}

impl MemoryDownloads {
    fn kept(&self) -> std::sync::MutexGuard<'_, Vec<(Track, PathBuf)>> {
        self.files
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn kept_lyrics(&self) -> std::sync::MutexGuard<'_, Vec<(TrackId, Lyrics)>> {
        self.lyrics
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl LyricsLibrary for MemoryDownloads {
    fn lyrics(&self, track: &TrackId) -> Result<Option<Lyrics>, LibraryError> {
        let kept = self.kept_lyrics();
        let found = kept.iter().find(|(kept, _)| kept == track);
        Ok(found.map(|(_, lyrics)| lyrics.clone()))
    }

    fn keep_lyrics(&mut self, track: &TrackId, lyrics: &Lyrics) -> Result<(), LibraryError> {
        self.forget_lyrics(track)?;
        self.kept_lyrics().push((track.clone(), lyrics.clone()));
        Ok(())
    }

    fn forget_lyrics(&mut self, track: &TrackId) -> Result<(), LibraryError> {
        self.kept_lyrics().retain(|(kept, _)| kept != track);
        Ok(())
    }
}

impl DownloadLibrary for MemoryDownloads {
    fn downloads(&self) -> Result<Vec<Track>, LibraryError> {
        Ok(self
            .kept()
            .iter()
            .rev()
            .map(|(track, _)| track.clone())
            .collect())
    }

    fn downloaded_file(&self, track: &TrackId) -> Result<Option<PathBuf>, LibraryError> {
        let kept = self.kept();
        let found = kept.iter().find(|(kept, _)| kept.id() == track);
        Ok(found.map(|(_, file)| file.clone()))
    }

    fn keep_download(&mut self, track: &Track, file: &Path) -> Result<(), LibraryError> {
        self.kept().push((track.clone(), file.to_owned()));
        Ok(())
    }

    fn forget_download(&mut self, track: &TrackId) -> Result<(), LibraryError> {
        self.kept().retain(|(kept, _)| kept.id() != track);
        Ok(())
    }
}

type Meanwhile = Box<dyn FnMut()>;

/// Makes a file named after each track, and remembers what was asked.
#[derive(Clone, Default)]
pub struct RecordingFiles {
    pub fetched: Rc<RefCell<Vec<String>>>,
    pub deleted: Rc<RefCell<Vec<PathBuf>>>,
    /// Run once, while the next track is being fetched.
    pub during_fetch: Rc<RefCell<Option<Meanwhile>>>,
}

impl TrackFiles for RecordingFiles {
    fn fetch(&self, track: &Track) -> Result<PathBuf, DownloadError> {
        if track.id().to_string() == "youtube:broken" {
            return Err(DownloadError("private video".into()));
        }
        self.fetched.borrow_mut().push(track.id().to_string());
        let meanwhile = self.during_fetch.borrow_mut().take();
        if let Some(mut meanwhile) = meanwhile {
            meanwhile();
        }
        Ok(PathBuf::from(format!("{}.webm", track.title)))
    }

    /// A byte for each letter of the name.
    fn size(&self, file: &Path) -> Result<u64, DownloadError> {
        Ok(file.as_os_str().len() as u64)
    }

    fn delete(&self, file: &Path) -> Result<(), DownloadError> {
        self.deleted.borrow_mut().push(file.to_owned());
        Ok(())
    }
}
