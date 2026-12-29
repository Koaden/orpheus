//! What the page can ask. Each answer is what it should show next.

use std::fmt::Display;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use orpheus_application::PlayQueueError;
#[cfg(not(target_os = "android"))]
use orpheus_domain::Volume;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use crate::platform::Session;
use crate::view::{RepeatMode, TrackView, View};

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
pub fn open<R: Runtime>(app: &AppHandle<R>, session: Session) {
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
    let tracks = shared.lock().recent_tracks();
    let tracks = tracks.map_err(|error| error.to_string())?;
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
    act(&shared, |session| session.play_track.toggle_pause())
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
        .play_track
        .set_volume(Volume::new(percent))
        .map_err(|error| error.to_string())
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
