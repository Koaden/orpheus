use tauri::{AppHandle, Runtime, State};

use super::Shared;
use super::downloads::keep_in_background;
use crate::failure::{Failure, playlist_id, track_id};
use crate::view::{PlaylistView, TrackView};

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
    let id = shared.lock().create_playlist(&name).map_err(Failure::of)?;
    Ok(id.to_string())
}

#[tauri::command(async)]
pub fn delete_playlist(shared: State<'_, Shared>, id: String) -> Result<(), Failure> {
    shared
        .lock()
        .delete_playlist(&playlist_id(id)?)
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
        .set_playlist_picture(&playlist_id(id)?, picture.as_deref())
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
    let added = shared.lock().set_in_playlist(&id, &track, held);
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
