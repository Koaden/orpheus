use std::cell::RefCell;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use orpheus_application::{PlayQueueError, Ports, Session, SessionError};
use orpheus_domain::{
    Album, AlbumId, AlbumPage, Artist, ArtistId, ArtistPage, AudioPlayer, CatalogError,
    CollectionLibrary, Discography, DownloadError, DownloadLibrary, HistoryError, LibraryError,
    Listen, ListeningHistory, Lyrics, LyricsCandidate, LyricsError, LyricsLibrary, LyricsSource,
    PlainLyrics, PlayerError, PlayerStatus, Playlist, PlaylistArt, PlaylistId, PlaylistLibrary,
    PlaylistName, PlaylistPicture, ResolveError, ResumeMemory, ResumePoint, SearchResults,
    StreamNeed, StreamResolver, StreamUrl, Track, TrackCatalog, TrackFiles, TrackId, Volume,
    VolumeControl, VolumeMemory,
};
use orpheus_tests::{AlwaysFirst, playlist_id};

#[derive(Clone, Default)]
pub struct FixedCatalog {
    pub found: Vec<Track>,
    pub radio: Vec<Track>,
    pub artist: Option<ArtistPage>,
    pub album: Option<AlbumPage>,
}

impl TrackCatalog for FixedCatalog {
    fn search(&self, _query: &str) -> Result<SearchResults, CatalogError> {
        Ok(SearchResults {
            tracks: self.found.clone(),
            ..SearchResults::default()
        })
    }

    fn radio(&self, _seed: &Track) -> Result<Vec<Track>, CatalogError> {
        Ok(self.radio.clone())
    }
}

impl Discography for FixedCatalog {
    fn artist(&self, _id: &ArtistId) -> Result<ArtistPage, CatalogError> {
        let page = self.artist.clone();
        page.ok_or_else(|| CatalogError::Unavailable("no such artist".into()))
    }

    fn has_artist_page(&self, _id: &ArtistId) -> Result<bool, CatalogError> {
        Ok(self.artist.is_some())
    }

    fn album(&self, _id: &AlbumId) -> Result<AlbumPage, CatalogError> {
        let page = self.album.clone();
        page.ok_or_else(|| CatalogError::Unavailable("no such album".into()))
    }
}

/// The session on fakes, whose catalog or resolver a test can swap.
pub struct Fakes<C = FixedCatalog, R = UrlFromId>(PhantomData<(C, R)>);

impl<C, R> Ports for Fakes<C, R>
where
    C: TrackCatalog + Discography + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
{
    type Catalog = C;
    type Resolver = R;
    type Player = RecordingPlayer;
    type Randomness = AlwaysFirst;
    type Library = MemoryLibrary;
}

pub type Listener = Session<Fakes>;

pub fn open_session<C, R>(
    catalog: C,
    resolver: R,
    player: &RecordingPlayer,
    library: MemoryLibrary,
) -> Session<Fakes<C, R>>
where
    C: TrackCatalog + Discography + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
{
    Session::new(catalog, resolver, player.clone(), AlwaysFirst, library)
}

/// A session whose search has found these tracks, with an empty radio.
pub fn searched(found: Vec<Track>, player: &RecordingPlayer) -> Result<Listener, SessionError> {
    with_radio(found, Vec::new(), player)
}

pub fn with_radio(
    found: Vec<Track>,
    radio: Vec<Track>,
    player: &RecordingPlayer,
) -> Result<Listener, SessionError> {
    let catalog = FixedCatalog {
        found,
        radio,
        ..FixedCatalog::default()
    };
    let history = MemoryLibrary::default();
    let mut session = open_session(catalog, UrlFromId, player, history);
    session.search("query").map_err(PlayQueueError::from)?;
    Ok(session)
}

pub struct UrlFromId;

impl StreamResolver for UrlFromId {
    fn resolve(&self, track: &Track, need: StreamNeed) -> Result<StreamUrl, ResolveError> {
        if track.id().to_string() == "youtube:broken" {
            return Err(ResolveError("private video".into()));
        }
        Ok(match need {
            StreamNeed::Fast => StreamUrl(track.id().to_string()),
            StreamNeed::Reliable => StreamUrl(format!("reliable {}", track.id())),
        })
    }
}

#[derive(Clone, Default)]
pub struct RecordingPlayer {
    pub played: Rc<RefCell<Vec<String>>>,
    /// The titles the player was given to show.
    pub shown: Rc<RefCell<Vec<String>>>,
    pub finished: Rc<RefCell<bool>>,
    pub failed: Rc<RefCell<bool>>,
    pub idle: Rc<RefCell<bool>>,
    pub paused: Rc<RefCell<bool>>,
    /// Whether the player was stopped for good since it last played.
    pub stopped: Rc<RefCell<bool>>,
    /// Where the player says it is, moved by seeking.
    pub position: Rc<RefCell<Option<Duration>>>,
    pub volume: Rc<RefCell<Volume>>,
}

impl AudioPlayer for RecordingPlayer {
    fn play(&mut self, track: &Track, url: &StreamUrl, from: Duration) -> Result<(), PlayerError> {
        if !from.is_zero() {
            *self.position.borrow_mut() = Some(from);
        }
        self.shown.borrow_mut().push(track.title.clone());
        self.played.borrow_mut().push(url.0.clone());
        *self.finished.borrow_mut() = false;
        *self.failed.borrow_mut() = false;
        *self.idle.borrow_mut() = false;
        *self.stopped.borrow_mut() = false;
        *self.paused.borrow_mut() = false;
        Ok(())
    }

    fn toggle_pause(&mut self) -> Result<(), PlayerError> {
        let paused = *self.paused.borrow();
        *self.paused.borrow_mut() = !paused;
        Ok(())
    }

    fn paused(&self) -> Option<bool> {
        Some(*self.paused.borrow())
    }

    fn stop(&mut self) {
        *self.stopped.borrow_mut() = true;
        self.interrupt();
    }

    fn interrupt(&mut self) {
        *self.finished.borrow_mut() = false;
    }

    fn status(&mut self) -> PlayerStatus {
        if *self.idle.borrow() {
            PlayerStatus::Idle
        } else if *self.failed.borrow() {
            PlayerStatus::Failed
        } else if *self.finished.borrow() {
            PlayerStatus::Finished
        } else {
            PlayerStatus::Playing
        }
    }

    fn position(&mut self) -> Option<Duration> {
        *self.position.borrow()
    }

    fn seek(&mut self, position: Duration) -> Result<(), PlayerError> {
        *self.position.borrow_mut() = Some(position);
        Ok(())
    }
}

impl VolumeControl for RecordingPlayer {
    fn volume(&self) -> Volume {
        *self.volume.borrow()
    }

    fn set_volume(&mut self, volume: Volume) -> Result<(), PlayerError> {
        *self.volume.borrow_mut() = volume;
        Ok(())
    }
}

type Named = (PlaylistId, Option<PlaylistName>);

#[derive(Clone, Default)]
pub struct MemoryLibrary {
    pub playlists: Rc<RefCell<Vec<Named>>>,
    pub saved: Rc<RefCell<Vec<(PlaylistId, Track)>>>,
    pictures: Rc<RefCell<Vec<(PlaylistId, PlaylistPicture)>>>,
    shuffled: Rc<RefCell<Vec<PlaylistId>>>,
    pub volume: Rc<RefCell<Option<Volume>>>,
    pub resume: Rc<RefCell<Option<ResumePoint>>>,
    pub downloads: MemoryDownloads,
    listens: Rc<RefCell<Vec<Listen>>>,
    held: Rc<RefCell<Option<Listen>>>,
    artists: Rc<RefCell<Vec<Artist>>>,
    albums: Rc<RefCell<Vec<Album>>>,
}

impl MemoryLibrary {
    /// The track and the seconds heard of each listen, oldest first.
    pub fn recorded(&self) -> Vec<(String, u64)> {
        let listens = self.listens.borrow();
        listens
            .iter()
            .map(|listen| (listen.track.id().to_string(), listen.listened.as_secs()))
            .collect()
    }

    /// The seconds of the listen held.
    pub fn held(&self) -> Option<u64> {
        let held = self.held.borrow();
        held.as_ref().map(|listen| listen.listened.as_secs())
    }
}

impl ListeningHistory for MemoryLibrary {
    fn record(&mut self, listen: &Listen) -> Result<(), HistoryError> {
        self.held.take();
        self.listens.borrow_mut().push(listen.clone());
        Ok(())
    }

    fn hold(&mut self, listen: &Listen) -> Result<(), HistoryError> {
        self.held.replace(Some(listen.clone()));
        Ok(())
    }

    fn recent_tracks(&self, limit: usize) -> Result<Vec<Track>, HistoryError> {
        let mut recent: Vec<Track> = Vec::new();
        for listen in self.listens.borrow().iter().rev() {
            if !recent.contains(&listen.track) {
                recent.push(listen.track.clone());
            }
        }
        recent.truncate(limit);
        Ok(recent)
    }
}

impl VolumeMemory for MemoryLibrary {
    fn remembered_volume(&self) -> Result<Option<Volume>, LibraryError> {
        Ok(*self.volume.borrow())
    }

    fn remember_volume(&mut self, volume: Volume) -> Result<(), LibraryError> {
        self.volume.replace(Some(volume));
        Ok(())
    }
}

impl ResumeMemory for MemoryLibrary {
    fn remembered_resume_point(&self) -> Result<Option<ResumePoint>, LibraryError> {
        Ok(self.resume.borrow().clone())
    }

    fn remember_resume_point(&mut self, point: &ResumePoint) -> Result<(), LibraryError> {
        self.resume.replace(Some(point.clone()));
        Ok(())
    }
}

impl PlaylistLibrary for MemoryLibrary {
    fn playlists(&self) -> Result<Vec<Playlist>, LibraryError> {
        let liked = (PlaylistId::liked(), None);
        Ok(std::iter::once(liked)
            .chain(self.playlists.borrow().clone())
            .map(|(id, name)| {
                let tracks = self.playlist_tracks(&id).unwrap_or_default();
                let pictures = self.pictures.borrow();
                let picture = pictures.iter().find(|(pictured, _)| *pictured == id);
                let art = PlaylistArt::of(
                    picture.map(|(_, picture)| picture.clone()),
                    tracks.iter().filter_map(|track| track.cover.clone()),
                );
                Playlist {
                    shuffled: self.shuffled.borrow().contains(&id),
                    id,
                    name,
                    size: tracks.len(),
                    art,
                }
            })
            .collect())
    }

    fn playlist_tracks(&self, playlist: &PlaylistId) -> Result<Vec<Track>, LibraryError> {
        Ok(self
            .saved
            .borrow()
            .iter()
            .filter(|(id, _)| id == playlist)
            .map(|(_, track)| track.clone())
            .collect())
    }

    fn create_playlist(&mut self, name: &PlaylistName) -> Result<PlaylistId, LibraryError> {
        let id = playlist_id(format!("playlist-{}", self.playlists.borrow().len()));
        self.playlists
            .borrow_mut()
            .push((id.clone(), Some(name.clone())));
        Ok(id)
    }

    fn delete_playlist(&mut self, playlist: &PlaylistId) -> Result<(), LibraryError> {
        self.playlists.borrow_mut().retain(|(id, _)| id != playlist);
        self.saved.borrow_mut().retain(|(id, _)| id != playlist);
        self.pictures.borrow_mut().retain(|(id, _)| id != playlist);
        Ok(())
    }

    fn rename_playlist(
        &mut self,
        playlist: &PlaylistId,
        name: &PlaylistName,
    ) -> Result<(), LibraryError> {
        for (id, kept) in self.playlists.borrow_mut().iter_mut() {
            if id == playlist {
                *kept = Some(name.clone());
            }
        }
        Ok(())
    }

    fn set_playlist_shuffle(
        &mut self,
        playlist: &PlaylistId,
        shuffled: bool,
    ) -> Result<(), LibraryError> {
        let mut kept = self.shuffled.borrow_mut();
        kept.retain(|id| id != playlist);
        kept.extend(shuffled.then(|| playlist.clone()));
        Ok(())
    }

    fn move_in_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
        to: usize,
    ) -> Result<(), LibraryError> {
        let mut saved = self.saved.borrow_mut();
        let (mut held, others): (Vec<_>, Vec<_>) =
            saved.drain(..).partition(|(id, _)| id == playlist);
        if let Some(from) = held.iter().position(|(_, kept)| kept.id() == track) {
            let moved = held.remove(from);
            held.insert(to.min(held.len()), moved);
        }
        saved.extend(others);
        saved.extend(held);
        Ok(())
    }

    fn set_playlist_picture(
        &mut self,
        playlist: &PlaylistId,
        picture: Option<&PlaylistPicture>,
    ) -> Result<(), LibraryError> {
        let mut pictures = self.pictures.borrow_mut();
        pictures.retain(|(id, _)| id != playlist);
        pictures.extend(picture.map(|picture| (playlist.clone(), picture.clone())));
        Ok(())
    }

    fn add_to_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &Track,
    ) -> Result<(), LibraryError> {
        let held = self.playlist_tracks(playlist)?;
        if !held.iter().any(|kept| kept.id() == track.id()) {
            self.saved
                .borrow_mut()
                .push((playlist.clone(), track.clone()));
        }
        Ok(())
    }

    fn remove_from_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
    ) -> Result<(), LibraryError> {
        self.saved
            .borrow_mut()
            .retain(|(id, kept)| id != playlist || kept.id() != track);
        Ok(())
    }
}

impl DownloadLibrary for MemoryLibrary {
    fn downloads(&self) -> Result<Vec<Track>, LibraryError> {
        self.downloads.downloads()
    }

    fn downloaded_file(&self, track: &TrackId) -> Result<Option<PathBuf>, LibraryError> {
        self.downloads.downloaded_file(track)
    }

    fn keep_download(&mut self, track: &Track, file: &Path) -> Result<(), LibraryError> {
        self.downloads.keep_download(track, file)
    }

    fn forget_download(&mut self, track: &TrackId) -> Result<(), LibraryError> {
        self.downloads.forget_download(track)
    }
}

impl CollectionLibrary for MemoryLibrary {
    fn followed_artists(&self) -> Result<Vec<Artist>, LibraryError> {
        Ok(self.artists.borrow().clone())
    }

    fn follow_artist(&mut self, artist: &Artist) -> Result<(), LibraryError> {
        self.artists.borrow_mut().push(artist.clone());
        Ok(())
    }

    fn unfollow_artist(&mut self, artist: &ArtistId) -> Result<(), LibraryError> {
        self.artists.borrow_mut().retain(|kept| kept.id != *artist);
        Ok(())
    }

    fn saved_albums(&self) -> Result<Vec<Album>, LibraryError> {
        Ok(self.albums.borrow().clone())
    }

    fn save_album(&mut self, album: &Album) -> Result<(), LibraryError> {
        self.albums.borrow_mut().push(album.clone());
        Ok(())
    }

    fn remove_album(&mut self, album: &AlbumId) -> Result<(), LibraryError> {
        self.albums.borrow_mut().retain(|kept| kept.id != *album);
        Ok(())
    }
}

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

/// Knows the same words of every track, or nothing, and counts what it was asked.
#[derive(Clone, Default)]
pub struct FixedLyrics {
    pub words: Option<&'static str>,
    pub down: bool,
    pub asked: Rc<RefCell<usize>>,
}

impl FixedLyrics {
    pub fn singing(words: &'static str) -> Self {
        Self {
            words: Some(words),
            ..Self::default()
        }
    }
}

impl LyricsSource for FixedLyrics {
    fn candidates(&self, _track: &Track) -> Result<Vec<LyricsCandidate>, LyricsError> {
        *self.asked.borrow_mut() += 1;
        if self.down {
            return Err(LyricsError("no answer".into()));
        }
        let candidate = |words| LyricsCandidate {
            plain: PlainLyrics::new(words),
            ..LyricsCandidate::default()
        };
        Ok(self.words.map(candidate).into_iter().collect())
    }
}
