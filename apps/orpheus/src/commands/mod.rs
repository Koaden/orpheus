//! What the page can ask. Each answer is what it should show next.

use std::fmt::Display;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use orpheus_application::{PlayQueueError, Problem};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_opener::OpenerExt;

use crate::failure::Failure;
use crate::platform::Session;
use crate::view::{Stage, View};
use lyrics::ShownLyrics;

pub mod catalog;
pub mod collection;
pub mod downloads;
pub mod lyrics;
pub mod playback;
pub mod playlists;
pub mod queue;
pub mod suggestions;
pub mod sync;
mod ticker;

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
    thread::spawn(move || ticker::run(&app));
}

/// Emitting fails only while the page is gone, and it asks for the state when back.
pub fn emit<R: Runtime>(app: &AppHandle<R>, event: &str, payload: impl Serialize + Clone) {
    if let Err(error) = app.emit(event, payload) {
        log::debug!("{event} not told to the page: {error}");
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
pub fn open_source_code<R: Runtime>(app: AppHandle<R>) -> Result<(), Failure> {
    app.opener()
        .open_url(env!("CARGO_PKG_REPOSITORY"), None::<&str>)
        .map_err(|error| Failure::new(Problem::Other, error.to_string()))
}
