use std::sync::{Mutex, MutexGuard, PoisonError};

use orpheus_application::FollowedLyrics;
use orpheus_domain::Lyrics;
use tauri::{AppHandle, Manager, Runtime, State};

use super::Shared;
use crate::failure::{Failure, track_id};
use crate::platform::LyricsReader;
use crate::view::LyricsView;

/// Shared with the ticks, which tell the line being sung.
#[derive(Default)]
pub struct ShownLyrics(Mutex<FollowedLyrics>);

impl ShownLyrics {
    pub(super) fn lock(&self) -> MutexGuard<'_, FollowedLyrics> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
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
