//! What the page can ask. Each answer is what it should show next.

use std::fmt::Display;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use orpheus_application::PlayQueueError;
#[cfg(not(target_os = "android"))]
use orpheus_domain::Volume;
use orpheus_domain::{
    AlbumId, ArtistId, Discography, PlaylistArt, PlaylistId, Track, is_on_device,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use crate::platform::{Catalog, Downloads, Session};
use crate::view::{
    AlbumPageView, AlbumView, ArtistPageView, ArtistView, CollectionView, PlaylistView, RepeatMode,
    TrackView, View,
};

const TICK: Duration = Duration::from_millis(500);

/// Each is null while the player cannot tell.
#[derive(Serialize)]
pub struct Playback {
    seconds: Option<u64>,
    paused: Option<bool>,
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
    let _ = session.restore_resume_point();
    app.manage(Shared(Mutex::new(session)));
    let app = app.clone();
    thread::spawn(move || {
        loop {
            thread::sleep(TICK);
            tick(&app);
        }
    });
}

fn tick<R: Runtime>(app: &AppHandle<R>) {
    drive(app, Session::advance_if_finished);
    log_listen(app);
    keep_resume_point(app);
}

fn keep_resume_point<R: Runtime>(app: &AppHandle<R>) {
    let kept = app.state::<Shared>().lock().keep_resume_point();
    if let Err(error) = kept {
        let _ = app.emit("problem", error.to_string());
    }
}

fn log_listen<R: Runtime>(app: &AppHandle<R>) {
    let logged = app.state::<Shared>().lock().log_listen();
    match logged {
        Ok(true) => {
            let _ = app.emit("history", ());
        }
        Ok(false) => {}
        Err(error) => {
            let _ = app.emit("problem", error.to_string());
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
    let before = View::from(&*session);
    let done = action(&mut session);
    let after = View::from(&*session);
    // Emitting fails only while the page is gone, and it asks for the state when back.
    if after != before {
        let _ = app.emit("changed", after);
    }
    if let Err(error) = done {
        let _ = app.emit("problem", error.to_string());
    }
}

fn act<E: Display>(
    shared: &Shared,
    action: impl FnOnce(&mut Session) -> Result<(), E>,
) -> Result<View, String> {
    let mut session = shared.lock();
    action(&mut session).map_err(|error| error.to_string())?;
    Ok(View::from(&*session))
}

#[tauri::command(async)]
pub fn state(shared: State<'_, Shared>) -> View {
    View::from(&*shared.lock())
}

#[tauri::command(async)]
pub fn search(shared: State<'_, Shared>, query: String) -> Result<View, String> {
    act(&shared, |session| session.search(&query))
}

#[tauri::command(async)]
pub fn play(shared: State<'_, Shared>, index: usize) -> Result<View, String> {
    act(&shared, |session| session.play(index))
}

/// The tracks listened to, most recent first.
#[tauri::command(async)]
pub fn history(shared: State<'_, Shared>) -> Result<Vec<TrackView>, String> {
    let session = shared.lock();
    let tracks = session.recent_tracks();
    let tracks = tracks.map_err(|error| error.to_string())?;
    // The home screen shows them, and they are the likeliest to be played.
    session.get_ready(&tracks);
    Ok(tracks.iter().map(TrackView::from).collect())
}

#[tauri::command(async)]
pub fn play_recent(shared: State<'_, Shared>, track: String) -> Result<View, String> {
    act(&shared, |session| session.play_recent(&track))
}

#[tauri::command(async)]
pub fn add(shared: State<'_, Shared>, index: usize) -> Result<View, String> {
    act(&shared, |session| session.add(index).map(drop))
}

/// Says whether there was a next track.
#[tauri::command(async)]
pub fn next(shared: State<'_, Shared>) -> Result<bool, String> {
    shared.lock().play_next().map_err(|error| error.to_string())
}

#[tauri::command(async)]
pub fn previous(shared: State<'_, Shared>) -> Result<View, String> {
    act(&shared, Session::previous)
}

#[tauri::command(async)]
pub fn toggle_pause(shared: State<'_, Shared>) -> Result<View, String> {
    act(&shared, Session::toggle_pause)
}

/// Asked while a track is current: it moves, and pauses, without the page.
#[tauri::command(async)]
pub fn playback(shared: State<'_, Shared>) -> Playback {
    let mut session = shared.lock();
    Playback {
        seconds: session
            .play_track
            .position()
            .map(|position| position.as_secs()),
        paused: session.play_track.paused(),
    }
}

#[tauri::command(async)]
pub fn seek(shared: State<'_, Shared>, track: String, seconds: u64) -> Result<View, String> {
    act(&shared, |session| {
        session
            .play_track
            .seek(&track, Duration::from_secs(seconds))
    })
}

#[cfg(not(target_os = "android"))]
#[tauri::command(async)]
pub fn set_volume(shared: State<'_, Shared>, percent: u8) -> Result<(), String> {
    shared
        .lock()
        .set_volume(Volume::new(percent))
        .map_err(|error| error.to_string())
}

#[tauri::command(async)]
pub fn set_online(shared: State<'_, Shared>, online: bool) -> Result<(), String> {
    shared.lock().set_online(online).map_err(to_message)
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
) -> Result<Vec<PlaylistView>, String> {
    let session = shared.lock();
    let playlists = session.playlists.all().map_err(to_message)?;
    let kept = session.downloads().map_err(to_message)?;
    playlists
        .into_iter()
        .map(|playlist| {
            let tracks = session.playlists.tracks(&playlist.id).map_err(to_message)?;
            let holds = track
                .as_ref()
                .is_some_and(|asked| tracks.iter().any(|held| held.id.to_string() == *asked));
            let downloaded = is_on_device(&tracks, |id| kept.iter().any(|kept| kept.id == *id));
            let pictured = matches!(playlist.art, PlaylistArt::Picture(_));
            let art = match playlist.art {
                PlaylistArt::Picture(picture) => vec![picture.as_str().to_owned()],
                PlaylistArt::Mosaic(covers) => covers.into(),
                PlaylistArt::Cover(cover) => vec![cover],
                PlaylistArt::Blank => Vec::new(),
            };
            Ok(PlaylistView {
                id: playlist.id.to_string(),
                name: playlist.name.map(|name| name.as_str().to_owned()),
                size: playlist.size,
                art,
                pictured,
                shuffle: playlist.shuffled,
                holds,
                downloaded,
            })
        })
        .collect()
}

#[tauri::command(async)]
pub fn playlist(shared: State<'_, Shared>, id: String) -> Result<Vec<TrackView>, String> {
    let mut session = shared.lock();
    let tracks = session
        .open_playlist(&PlaylistId::new(id))
        .map_err(to_message)?;
    Ok(tracks.iter().map(TrackView::from).collect())
}

#[tauri::command(async)]
pub fn create_playlist(shared: State<'_, Shared>, name: String) -> Result<String, String> {
    let id = shared.lock().playlists.create(&name).map_err(to_message)?;
    Ok(id.to_string())
}

#[tauri::command(async)]
pub fn delete_playlist(shared: State<'_, Shared>, id: String) -> Result<(), String> {
    shared
        .lock()
        .playlists
        .delete(&PlaylistId::new(id))
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn set_playlist_picture(
    shared: State<'_, Shared>,
    id: String,
    picture: Option<String>,
) -> Result<(), String> {
    shared
        .lock()
        .playlists
        .set_picture(&PlaylistId::new(id), picture.as_deref())
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn set_in_playlist<R: Runtime>(
    app: AppHandle<R>,
    shared: State<'_, Shared>,
    id: String,
    track: String,
    held: bool,
) -> Result<(), String> {
    let id = PlaylistId::new(id);
    let added = {
        let mut session = shared.lock();
        if held {
            session.add_to_playlist(&id, &track)
        } else {
            session.remove_from_playlist(&id, &track).map(|()| None)
        }
    };
    keep_in_background(&app, added.map_err(to_message)?);
    Ok(())
}

#[tauri::command(async)]
pub fn like<R: Runtime>(
    app: AppHandle<R>,
    shared: State<'_, Shared>,
    track: String,
) -> Result<(), String> {
    let added = shared.lock().like(&track);
    keep_in_background(&app, added.map_err(to_message)?);
    Ok(())
}

#[tauri::command(async)]
pub fn add_track(shared: State<'_, Shared>, track: String) -> Result<(), String> {
    shared
        .lock()
        .add_track(&track)
        .map(drop)
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn play_playlist(
    shared: State<'_, Shared>,
    id: String,
    index: Option<usize>,
) -> Result<(), String> {
    shared
        .lock()
        .play_playlist(&PlaylistId::new(id), index)
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn rename_playlist(shared: State<'_, Shared>, id: String, name: String) -> Result<(), String> {
    shared
        .lock()
        .rename_playlist(&PlaylistId::new(id), &name)
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn set_playlist_shuffle(shared: State<'_, Shared>, id: String, on: bool) -> Result<(), String> {
    shared
        .lock()
        .set_playlist_shuffle(&PlaylistId::new(id), on)
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn move_in_playlist(
    shared: State<'_, Shared>,
    id: String,
    track: String,
    to: usize,
) -> Result<(), String> {
    shared
        .lock()
        .move_in_playlist(&PlaylistId::new(id), &track, to)
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn skip_to_in_queue(shared: State<'_, Shared>, position: usize) -> Result<View, String> {
    act(&shared, |session| session.skip_to_in_queue(position))
}

#[tauri::command(async)]
pub fn remove_from_queue(shared: State<'_, Shared>, position: usize) -> Result<(), String> {
    shared
        .lock()
        .remove_from_queue(position)
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn move_in_queue(shared: State<'_, Shared>, from: usize, to: usize) -> Result<(), String> {
    shared.lock().move_in_queue(from, to).map_err(to_message)
}

/// The downloaded tracks, most recent first.
#[tauri::command(async)]
pub fn downloads(shared: State<'_, Shared>) -> Result<Vec<TrackView>, String> {
    let tracks = shared.lock().downloads().map_err(to_message)?;
    Ok(tracks.iter().map(TrackView::from).collect())
}

#[tauri::command(async)]
pub fn play_downloads(shared: State<'_, Shared>, index: usize) -> Result<(), String> {
    shared.lock().play_downloads(index).map_err(to_message)
}

#[tauri::command(async)]
pub fn download<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    track: String,
) -> Result<(), String> {
    let track = app.state::<Shared>().lock().shown_track(&track);
    keep(
        &app,
        downloads.inner().clone(),
        &[track.map_err(to_message)?],
    )
}

#[tauri::command(async)]
pub fn download_playlist<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    id: String,
) -> Result<(), String> {
    let tracks = tracks_of(&app, id)?;
    keep(&app, downloads.inner().clone(), &tracks)
}

#[tauri::command(async)]
pub fn remove_download<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    track: String,
) -> Result<(), String> {
    let track = app.state::<Shared>().lock().shown_track(&track);
    discard(
        &app,
        downloads.inner().clone(),
        &[track.map_err(to_message)?],
    )
}

#[tauri::command(async)]
pub fn remove_playlist_download<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    id: String,
) -> Result<(), String> {
    let tracks = tracks_of(&app, id)?;
    discard(&app, downloads.inner().clone(), &tracks)
}

#[tauri::command(async)]
pub fn artist(shared: State<'_, Shared>, id: String) -> Result<ArtistPageView, String> {
    let mut session = shared.lock();
    let page = session.open_artist(&ArtistId::new(id));
    page.map(ArtistPageView::from).map_err(to_message)
}

#[tauri::command(async)]
pub fn has_artist_page(catalog: State<'_, Catalog>, id: String) -> Result<bool, String> {
    catalog
        .has_artist_page(&ArtistId::new(id))
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn album(shared: State<'_, Shared>, id: String) -> Result<AlbumPageView, String> {
    let mut session = shared.lock();
    let page = session.open_album(&AlbumId::new(id));
    page.map(AlbumPageView::from).map_err(to_message)
}

#[tauri::command(async)]
pub fn play_artist(shared: State<'_, Shared>, id: String, index: usize) -> Result<(), String> {
    shared
        .lock()
        .play_artist(&ArtistId::new(id), index)
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn play_album(shared: State<'_, Shared>, id: String, index: usize) -> Result<(), String> {
    shared
        .lock()
        .play_album(&AlbumId::new(id), index)
        .map_err(to_message)
}

#[tauri::command(async)]
pub fn set_following(shared: State<'_, Shared>, id: String, following: bool) -> Result<(), String> {
    let mut session = shared.lock();
    let id = ArtistId::new(id);
    if following {
        session.follow_artist(&id).map_err(to_message)
    } else {
        session.collection.unfollow(&id).map_err(to_message)
    }
}

#[tauri::command(async)]
pub fn set_album_saved(shared: State<'_, Shared>, id: String, saved: bool) -> Result<(), String> {
    let mut session = shared.lock();
    let id = AlbumId::new(id);
    if saved {
        session.save_album(&id).map_err(to_message)
    } else {
        session.collection.remove(&id).map_err(to_message)
    }
}

#[tauri::command(async)]
pub fn collection(shared: State<'_, Shared>) -> Result<CollectionView, String> {
    let session = shared.lock();
    let artists = session.collection.artists().map_err(to_message)?;
    let albums = session.collection.albums().map_err(to_message)?;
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
) -> Result<(), String> {
    let tracks = tracks_of_album(&app, id)?;
    keep(&app, downloads.inner().clone(), &tracks)
}

#[tauri::command(async)]
pub fn remove_album_download<R: Runtime>(
    app: AppHandle<R>,
    downloads: State<'_, Downloads>,
    id: String,
) -> Result<(), String> {
    let tracks = tracks_of_album(&app, id)?;
    discard(&app, downloads.inner().clone(), &tracks)
}

fn tracks_of_album<R: Runtime>(app: &AppHandle<R>, album: String) -> Result<Vec<Track>, String> {
    let shared = app.state::<Shared>();
    let mut session = shared.lock();
    let page = session.open_album(&AlbumId::new(album));
    page.map(|page| page.tracks.clone()).map_err(to_message)
}

fn tracks_of<R: Runtime>(app: &AppHandle<R>, playlist: String) -> Result<Vec<Track>, String> {
    let shared = app.state::<Shared>();
    let session = shared.lock();
    session
        .playlists
        .tracks(&PlaylistId::new(playlist))
        .map_err(to_message)
}

/// Downloads take long: the session is only locked between two of them.
fn keep<R: Runtime>(
    app: &AppHandle<R>,
    mut downloads: Downloads,
    tracks: &[Track],
) -> Result<(), String> {
    for track in tracks {
        downloads.download(track).map_err(to_message)?;
        show_moved(app, track);
    }
    Ok(())
}

/// Adding to a playlist does not wait for the download it brings.
fn keep_in_background<R: Runtime>(app: &AppHandle<R>, track: Option<Track>) {
    let Some(track) = track else { return };
    let downloads = app.state::<Downloads>().inner().clone();
    let app = app.clone();
    thread::spawn(move || {
        if let Err(error) = keep(&app, downloads, &[track]) {
            let _ = app.emit("problem", error);
        }
    });
}

fn discard<R: Runtime>(
    app: &AppHandle<R>,
    mut downloads: Downloads,
    tracks: &[Track],
) -> Result<(), String> {
    for track in tracks {
        downloads.remove(&track.id).map_err(to_message)?;
        show_moved(app, track);
    }
    Ok(())
}

fn show_moved<R: Runtime>(app: &AppHandle<R>, track: &Track) {
    let shared = app.state::<Shared>();
    let mut session = shared.lock();
    session.download_moved(&track.id);
    let _ = app.emit("changed", View::from(&*session));
}

fn to_message(error: impl std::fmt::Display) -> String {
    error.to_string()
}
