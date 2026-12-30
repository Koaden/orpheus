//! What the page can ask. Each answer is what it should show next.

use std::fmt::Display;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use orpheus_application::{DownloadTracksError, FollowedLyrics, PlayQueueError, Problem};
#[cfg(not(target_os = "android"))]
use orpheus_domain::Volume;
use orpheus_domain::{Discography, Lyrics, Track};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use tauri_plugin_opener::OpenerExt;

use crate::failure::{Failure, album_id, artist_id, playlist_id, track_id};
use crate::platform::{Catalog, Downloads, LyricsReader, Session};
use crate::view::{
    AlbumPageView, AlbumView, ArtistPageView, ArtistView, CollectionView, LyricsView, PlaylistView,
    RepeatMode, Stage, TrackView, View,
};

const TICK: Duration = Duration::from_millis(500);

/// Each is null while the player cannot tell.
#[derive(Serialize)]
pub struct Playback {
    milliseconds: Option<u64>,
    paused: Option<bool>,
    /// The line being sung, for a track whose synced lyrics were shown.
    line: Option<usize>,
}

/// Shared with the ticks, which tell the line being sung.
#[derive(Default)]
pub struct ShownLyrics(Mutex<FollowedLyrics>);

impl ShownLyrics {
    fn lock(&self) -> MutexGuard<'_, FollowedLyrics> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Shared(Mutex<Session>);

impl Shared {
    pub fn lock(&self) -> MutexGuard<'_, Session> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Makes the session available to the commands and keeps chaining its tracks.
pub fn open<R: Runtime>(app: &AppHandle<R>, mut session: Session) {
    // Nothing to resume is no reason not to start.
    if let Err(error) = session.restore_resume_point() {
        log::warn!("resume point not restored: {error}");
    }
    app.manage(Shared(Mutex::new(session)));
    app.manage(ShownLyrics::default());
    let app = app.clone();
    thread::spawn(move || {
        loop {
            thread::sleep(TICK);
            tick(&app);
        }
    });
}

/// Emitting fails only while the page is gone, and it asks for the state when back.
pub fn emit<R: Runtime>(app: &AppHandle<R>, event: &str, payload: impl Serialize + Clone) {
    if let Err(error) = app.emit(event, payload) {
        log::debug!("{event} not told to the page: {error}");
    }
}

fn tick<R: Runtime>(app: &AppHandle<R>) {
    drive(app, Session::advance_if_finished);
    log_listen(app);
    keep_resume_point(app);
}

fn keep_resume_point<R: Runtime>(app: &AppHandle<R>) {
    let kept = app.state::<Shared>().lock().keep_resume_point();
    if let Err(error) = kept {
        emit(app, "problem", Failure::of(error));
    }
}

fn log_listen<R: Runtime>(app: &AppHandle<R>) {
    let logged = app.state::<Shared>().lock().log_listen();
    match logged {
        Ok(true) => {
            emit(app, "history", ());
        }
        Ok(false) => {}
        Err(error) => {
            emit(app, "problem", Failure::of(error));
        }
    }
}

/// Runs an action the page did not ask for, then tells it what changed.
pub fn drive<R: Runtime, T>(
    app: &AppHandle<R>,
    action: impl FnOnce(&mut Session) -> Result<T, PlayQueueError>,
) {
    let shared = app.state::<Shared>();
    let mut session = shared.lock();
    // Compared without what is read from the library, as this runs at every tick.
    let before = Stage::from(&*session);
    let done = action(&mut session);
    if Stage::from(&*session) != before {
        emit(app, "changed", View::from(&*session));
    }
    if let Err(error) = done {
        emit(app, "problem", Failure::of(error));
    }
}

fn act<E: Display>(
    shared: &Shared,
    action: impl FnOnce(&mut Session) -> Result<(), E>,
) -> Result<View, Failure>
where
    Problem: for<'a> From<&'a E>,
{
    let mut session = shared.lock();
    action(&mut session).map_err(Failure::of)?;
    Ok(View::from(&*session))
}

#[tauri::command(async)]
pub fn state(shared: State<'_, Shared>) -> View {
    View::from(&*shared.lock())
}

#[tauri::command(async)]
pub fn search(shared: State<'_, Shared>, query: String) -> Result<View, Failure> {
    act(&shared, |session| session.search(&query))
}

#[tauri::command(async)]
pub fn play(shared: State<'_, Shared>, index: usize) -> Result<View, Failure> {
    act(&shared, |session| session.play(index))
}

/// The tracks listened to, most recent first.
#[tauri::command(async)]
pub fn history(shared: State<'_, Shared>) -> Result<Vec<TrackView>, Failure> {
    let session = shared.lock();
    let tracks = session.recent_tracks();
    let tracks = tracks.map_err(Failure::of)?;
    // The home screen shows them, and they are the likeliest to be played.
    session.get_ready(&tracks);
    Ok(tracks.iter().map(TrackView::from).collect())
}

#[tauri::command(async)]
pub fn play_recent(shared: State<'_, Shared>, track: String) -> Result<View, Failure> {
    let track = track_id(&track)?;
    act(&shared, |session| session.play_recent(&track))
}

#[tauri::command(async)]
pub fn add(shared: State<'_, Shared>, index: usize) -> Result<View, Failure> {
    act(&shared, |session| session.add(index).map(drop))
}

/// Says whether there was a next track.
#[tauri::command(async)]
pub fn next(shared: State<'_, Shared>) -> Result<bool, Failure> {
    shared.lock().play_next().map_err(Failure::of)
}

#[tauri::command(async)]
pub fn previous(shared: State<'_, Shared>) -> Result<View, Failure> {
    act(&shared, Session::previous)
}

#[tauri::command(async)]
pub fn toggle_pause(shared: State<'_, Shared>) -> Result<View, Failure> {
    act(&shared, Session::toggle_pause)
}

/// Asked while a track is current: it moves, and pauses, without the page.
#[tauri::command(async)]
pub fn playback(shared: State<'_, Shared>, shown: State<'_, ShownLyrics>) -> Playback {
    let mut session = shared.lock();
    let position = session.play_track_mut().position();
    let current = session.play_track().current();
    Playback {
        line: current
            .zip(position)
            .and_then(|(track, position)| shown.lock().line(track.id(), position)),
        milliseconds: position
            .map(|position| u64::try_from(position.as_millis()).unwrap_or(u64::MAX)),
        paused: session.play_track().paused(),
    }
}

/// Fetched outside the session, which a slow answer would hold up.
#[tauri::command(async)]
pub fn lyrics<R: Runtime>(
    app: AppHandle<R>,
    reader: State<'_, LyricsReader>,
    shown: State<'_, ShownLyrics>,
    track: String,
) -> Result<LyricsView, Failure> {
    let track = app.state::<Shared>().lock().shown_track(&track_id(&track)?);
    let track = track.map_err(Failure::of)?;
    shown.lock().ask(track.id());
    let read = reader.inner().clone().read(&track).map_err(Failure::of)?;
    if let Some(Lyrics::Synced(synced)) = &read {
        shown.lock().answer(track.id(), synced);
    }
    Ok(LyricsView::from(read.as_ref()))
}

#[tauri::command(async)]
pub fn seek(shared: State<'_, Shared>, track: String, milliseconds: u64) -> Result<View, Failure> {
    let track = track_id(&track)?;
    act(&shared, |session| {
        session
            .play_track_mut()
            .seek(&track, Duration::from_millis(milliseconds))
    })
}

#[cfg(not(target_os = "android"))]
#[tauri::command(async)]
pub fn set_volume(shared: State<'_, Shared>, percent: u8) -> Result<(), Failure> {
    shared
        .lock()
        .set_volume(Volume::new(percent))
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn set_online(shared: State<'_, Shared>, online: bool) -> Result<(), Failure> {
    shared.lock().set_online(online).map_err(Failure::of)
}

#[tauri::command(async)]
pub fn set_shuffle(shared: State<'_, Shared>, on: bool) -> View {
    let mut session = shared.lock();
    session.set_shuffle(on);
    View::from(&*session)
}

#[tauri::command(async)]
pub fn set_repeat(shared: State<'_, Shared>, mode: RepeatMode) -> View {
    let mut session = shared.lock();
    session.set_repeat(mode.into());
    View::from(&*session)
}

/// The playlists, saying which hold the track asked about.
#[tauri::command(async)]
pub fn playlists(
    shared: State<'_, Shared>,
    track: Option<String>,
) -> Result<Vec<PlaylistView>, Failure> {
    let asked = track.as_deref().map(track_id).transpose()?;
    let listed = shared.lock().listed_playlists(asked.as_ref());
    Ok(listed
        .map_err(Failure::of)?
        .into_iter()
        .map(PlaylistView::from)
        .collect())
}

#[tauri::command(async)]
pub fn playlist(shared: State<'_, Shared>, id: String) -> Result<Vec<TrackView>, Failure> {
    let mut session = shared.lock();
    let tracks = session
        .open_playlist(&playlist_id(id)?)
        .map_err(Failure::of)?;
    Ok(tracks.iter().map(TrackView::from).collect())
}

#[tauri::command(async)]
pub fn create_playlist(shared: State<'_, Shared>, name: String) -> Result<String, Failure> {
    let id = shared.lock().playlists.create(&name).map_err(Failure::of)?;
    Ok(id.to_string())
}

#[tauri::command(async)]
pub fn delete_playlist(shared: State<'_, Shared>, id: String) -> Result<(), Failure> {
    shared
        .lock()
        .playlists
        .delete(&playlist_id(id)?)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn set_playlist_picture(
    shared: State<'_, Shared>,
    id: String,
    picture: Option<String>,
) -> Result<(), Failure> {
    shared
        .lock()
        .playlists
        .set_picture(&playlist_id(id)?, picture.as_deref())
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn set_in_playlist<R: Runtime>(
    app: AppHandle<R>,
    shared: State<'_, Shared>,
    id: String,
    track: String,
    held: bool,
) -> Result<(), Failure> {
    let id = playlist_id(id)?;
    let track = track_id(&track)?;
    let added = {
        let mut session = shared.lock();
        if held {
            session.add_to_playlist(&id, &track)
        } else {
            session.remove_from_playlist(&id, &track).map(|()| None)
        }
    };
    keep_in_background(&app, added.map_err(Failure::of)?);
    Ok(())
}

#[tauri::command(async)]
pub fn like<R: Runtime>(
    app: AppHandle<R>,
    shared: State<'_, Shared>,
    track: String,
) -> Result<(), Failure> {
    let added = shared.lock().like(&track_id(&track)?);
    keep_in_background(&app, added.map_err(Failure::of)?);
    Ok(())
}

#[tauri::command(async)]
pub fn add_track(shared: State<'_, Shared>, track: String) -> Result<(), Failure> {
    shared
        .lock()
        .add_track(&track_id(&track)?)
        .map(drop)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn play_playlist(
    shared: State<'_, Shared>,
    id: String,
    index: Option<usize>,
) -> Result<(), Failure> {
    shared
        .lock()
        .play_playlist(&playlist_id(id)?, index)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn rename_playlist(shared: State<'_, Shared>, id: String, name: String) -> Result<(), Failure> {
    shared
        .lock()
        .rename_playlist(&playlist_id(id)?, &name)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn set_playlist_shuffle(
    shared: State<'_, Shared>,
    id: String,
    on: bool,
) -> Result<(), Failure> {
    shared
        .lock()
        .set_playlist_shuffle(&playlist_id(id)?, on)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn move_in_playlist(
    shared: State<'_, Shared>,
    id: String,
    track: String,
    to: usize,
) -> Result<(), Failure> {
    shared
        .lock()
        .move_in_playlist(&playlist_id(id)?, &track_id(&track)?, to)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn skip_to_in_queue(shared: State<'_, Shared>, position: usize) -> Result<View, Failure> {
    act(&shared, |session| session.skip_to_in_queue(position))
}

#[tauri::command(async)]
pub fn remove_from_queue(shared: State<'_, Shared>, position: usize) -> Result<(), Failure> {
    shared
        .lock()
        .remove_from_queue(position)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn move_in_queue(shared: State<'_, Shared>, from: usize, to: usize) -> Result<(), Failure> {
    shared.lock().move_in_queue(from, to).map_err(Failure::of)
}

/// The downloaded tracks, most recent first.
#[tauri::command(async)]
pub fn downloads(shared: State<'_, Shared>) -> Result<Vec<TrackView>, Failure> {
    let tracks = shared.lock().on_device.tracks().map_err(Failure::of)?;
    Ok(tracks.iter().map(TrackView::from).collect())
}

#[tauri::command(async)]
pub fn downloads_size(downloads: State<'_, Downloads>) -> Result<u64, Failure> {
    downloads.size().map_err(storage_failure)
}

#[tauri::command(async)]
pub fn remove_all_downloads<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
) -> Result<(), Failure> {
    let mut downloads = downloads.inner().clone();
    downloads
        .remove_all(|track| show_moved(&app, track))
        .map_err(storage_failure)
}

/// Nothing is being downloaded, so the words of a failed download would mislead.
fn storage_failure(error: DownloadTracksError) -> Failure {
    Failure::new(Problem::Other, error.to_string())
}

#[tauri::command(async)]
pub fn open_source_code<R: Runtime>(app: AppHandle<R>) -> Result<(), Failure> {
    app.opener()
        .open_url(env!("CARGO_PKG_REPOSITORY"), None::<&str>)
        .map_err(|error| Failure::new(Problem::Other, error.to_string()))
}

#[tauri::command(async)]
pub fn play_downloads(shared: State<'_, Shared>, index: usize) -> Result<(), Failure> {
    shared.lock().play_downloads(index).map_err(Failure::of)
}

#[tauri::command(async)]
pub fn download<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    track: String,
) -> Result<(), Failure> {
    let track = app.state::<Shared>().lock().shown_track(&track_id(&track)?);
    keep(
        &app,
        downloads.inner().clone(),
        &[track.map_err(Failure::of)?],
    )
}

#[tauri::command(async)]
pub fn download_playlist<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    id: String,
) -> Result<(), Failure> {
    let tracks = tracks_of(&app, id)?;
    keep(&app, downloads.inner().clone(), &tracks)
}

#[tauri::command(async)]
pub fn remove_download<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    track: String,
) -> Result<(), Failure> {
    let track = app.state::<Shared>().lock().shown_track(&track_id(&track)?);
    discard(
        &app,
        downloads.inner().clone(),
        &[track.map_err(Failure::of)?],
    )
}

#[tauri::command(async)]
pub fn remove_playlist_download<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    id: String,
) -> Result<(), Failure> {
    let tracks = tracks_of(&app, id)?;
    discard(&app, downloads.inner().clone(), &tracks)
}

#[tauri::command(async)]
pub fn artist(shared: State<'_, Shared>, id: String) -> Result<ArtistPageView, Failure> {
    let mut session = shared.lock();
    let page = session.open_artist(&artist_id(id)?);
    page.map(ArtistPageView::from).map_err(Failure::of)
}

#[tauri::command(async)]
pub fn has_artist_page(catalog: State<'_, Catalog>, id: String) -> Result<bool, Failure> {
    catalog
        .has_artist_page(&artist_id(id)?)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn album(shared: State<'_, Shared>, id: String) -> Result<AlbumPageView, Failure> {
    let mut session = shared.lock();
    let page = session.open_album(&album_id(id)?);
    page.map(AlbumPageView::from).map_err(Failure::of)
}

#[tauri::command(async)]
pub fn play_artist(shared: State<'_, Shared>, id: String, index: usize) -> Result<(), Failure> {
    shared
        .lock()
        .play_artist(&artist_id(id)?, index)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn play_album(shared: State<'_, Shared>, id: String, index: usize) -> Result<(), Failure> {
    shared
        .lock()
        .play_album(&album_id(id)?, index)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn set_following(
    shared: State<'_, Shared>,
    id: String,
    following: bool,
) -> Result<(), Failure> {
    let mut session = shared.lock();
    let id = artist_id(id)?;
    if following {
        session.follow_artist(&id).map_err(Failure::of)
    } else {
        session.collection.unfollow(&id).map_err(Failure::of)
    }
}

#[tauri::command(async)]
pub fn set_album_saved(shared: State<'_, Shared>, id: String, saved: bool) -> Result<(), Failure> {
    let mut session = shared.lock();
    let id = album_id(id)?;
    if saved {
        session.save_album(&id).map_err(Failure::of)
    } else {
        session.collection.remove(&id).map_err(Failure::of)
    }
}

#[tauri::command(async)]
pub fn collection(shared: State<'_, Shared>) -> Result<CollectionView, Failure> {
    let session = shared.lock();
    let artists = session.collection.artists().map_err(Failure::of)?;
    let albums = session.collection.albums().map_err(Failure::of)?;
    Ok(CollectionView {
        artists: artists.iter().map(ArtistView::from).collect(),
        albums: albums.iter().map(AlbumView::from).collect(),
    })
}

#[tauri::command(async)]
pub fn download_album<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    id: String,
) -> Result<(), Failure> {
    let tracks = tracks_of_album(&app, id)?;
    keep(&app, downloads.inner().clone(), &tracks)
}

#[tauri::command(async)]
pub fn remove_album_download<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    id: String,
) -> Result<(), Failure> {
    let tracks = tracks_of_album(&app, id)?;
    discard(&app, downloads.inner().clone(), &tracks)
}

fn tracks_of_album<R: Runtime>(app: &AppHandle<R>, album: String) -> Result<Vec<Track>, Failure> {
    let shared = app.state::<Shared>();
    let mut session = shared.lock();
    let page = session.open_album(&album_id(album)?);
    page.map(|page| page.tracks.clone()).map_err(Failure::of)
}

fn tracks_of<R: Runtime>(app: &AppHandle<R>, playlist: String) -> Result<Vec<Track>, Failure> {
    let shared = app.state::<Shared>();
    let session = shared.lock();
    session
        .playlists
        .tracks(&playlist_id(playlist)?)
        .map_err(Failure::of)
}

/// Downloads take long: the session is only locked between two of them.
fn keep<R: Runtime>(
    app: &AppHandle<R>,
    mut downloads: Downloads,
    tracks: &[Track],
) -> Result<(), Failure> {
    downloads
        .download(tracks, |track| show_moved(app, track))
        .map_err(Failure::of)
}

/// Adding to a playlist does not wait for the download it brings.
fn keep_in_background<R: Runtime>(app: &AppHandle<R>, track: Option<Track>) {
    let Some(track) = track else { return };
    let downloads = app.state::<Downloads>().inner().clone();
    let app = app.clone();
    thread::spawn(move || {
        if let Err(error) = keep(&app, downloads, &[track]) {
            emit(&app, "problem", error);
        }
    });
}

fn discard<R: Runtime>(
    app: &AppHandle<R>,
    mut downloads: Downloads,
    tracks: &[Track],
) -> Result<(), Failure> {
    for track in tracks {
        downloads.remove(track.id()).map_err(Failure::of)?;
        show_moved(app, track);
    }
    Ok(())
}

fn show_moved<R: Runtime>(app: &AppHandle<R>, track: &Track) {
    let shared = app.state::<Shared>();
    let mut session = shared.lock();
    session.download_moved(track.id());
    emit(app, "changed", View::from(&*session));
}
