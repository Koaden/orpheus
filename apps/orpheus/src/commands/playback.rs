use std::time::Duration;

#[cfg(not(target_os = "android"))]
use orpheus_domain::Volume;
use serde::Serialize;
use tauri::{AppHandle, Runtime, State};

use super::lyrics::ShownLyrics;
use super::{Shared, act, emit};
use crate::failure::{Failure, album_id, artist_id, playlist_id, track_id};
use crate::platform::Session;
use crate::view::{RepeatMode, TrackView, View};

/// Each is null while the player cannot tell.
#[derive(Serialize)]
pub struct Playback {
    milliseconds: Option<u64>,
    paused: Option<bool>,
    /// The line being sung, for a track whose synced lyrics were shown.
    line: Option<usize>,
}

#[tauri::command(async)]
pub fn state(shared: State<'_, Shared>) -> View {
    View::from(&*shared.lock())
}

#[tauri::command(async)]
pub fn play(shared: State<'_, Shared>, index: usize) -> Result<View, Failure> {
    act(&shared, |session| session.play(index))
}

#[tauri::command(async)]
pub fn play_recent(shared: State<'_, Shared>, track: String) -> Result<View, Failure> {
    let track = track_id(&track)?;
    act(&shared, |session| session.play_recent(&track))
}

#[tauri::command(async)]
pub fn play_picked(shared: State<'_, Shared>, track: String) -> Result<View, Failure> {
    let track = track_id(&track)?;
    act(&shared, |session| session.play_picked(&track))
}

#[tauri::command(async)]
pub fn play_song(shared: State<'_, Shared>, track: String) -> Result<View, Failure> {
    let track = track_id(&track)?;
    act(&shared, |session| session.play_song(&track))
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
pub fn set_online<R: Runtime>(
    app: AppHandle<R>,
    shared: State<'_, Shared>,
    online: bool,
) -> Result<(), Failure> {
    shared.lock().set_online(online).map_err(Failure::of)?;
    // None were given while offline.
    if online {
        emit(&app, "suggestions", ());
    }
    Ok(())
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
pub fn play_downloads(shared: State<'_, Shared>, index: usize) -> Result<(), Failure> {
    shared.lock().play_downloads(index).map_err(Failure::of)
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
