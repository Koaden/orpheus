use std::thread;

use orpheus_application::{DownloadTracksError, Problem};
use orpheus_domain::Track;
use tauri::{AppHandle, Manager, Runtime, State};

use super::{Shared, emit};
use crate::failure::{Failure, album_id, playlist_id, track_id};
use crate::platform::Downloads;
use crate::view::{TrackView, View};

/// The downloaded tracks, most recent first.
#[tauri::command(async)]
pub fn downloads(shared: State<'_, Shared>) -> Result<Vec<TrackView>, Failure> {
    let tracks = shared.lock().on_device().tracks().map_err(Failure::of)?;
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
    let tracks = session.album_tracks(&album_id(album)?);
    tracks.map_err(Failure::of)
}

fn tracks_of<R: Runtime>(app: &AppHandle<R>, playlist: String) -> Result<Vec<Track>, Failure> {
    let shared = app.state::<Shared>();
    let session = shared.lock();
    session
        .playlists()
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
pub fn keep_in_background<R: Runtime>(app: &AppHandle<R>, track: Option<Track>) {
    download_in_background(app, track.into_iter().collect());
}

pub fn download_in_background<R: Runtime>(app: &AppHandle<R>, tracks: Vec<Track>) {
    if tracks.is_empty() {
        return;
    }
    let downloads = app.state::<Downloads>().inner().clone();
    let app = app.clone();
    thread::spawn(move || {
        if let Err(error) = keep(&app, downloads, &tracks) {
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
