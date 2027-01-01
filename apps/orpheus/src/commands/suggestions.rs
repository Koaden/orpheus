use std::thread;
use std::time::SystemTime;

use orpheus_domain::{KeptMix, MixSubject};

use tauri::{AppHandle, Manager, Runtime, State};

use super::{Shared, emit};
use crate::failure::{Failure, track_id};
use crate::view::{AlbumView, MixPageView, MixView};

/// Answers with what is known. When the genres are out of date, the page is told
/// once there are better.
#[tauri::command(async)]
pub fn suggested_mixes<R: Runtime>(
    app: AppHandle<R>,
    shared: State<'_, Shared>,
) -> Result<Vec<MixView>, Failure> {
    let shelf = shared.lock().suggested_mixes(SystemTime::now());
    let shelf = shelf.map_err(Failure::of)?;
    if let Some(refresh) = shelf.refresh {
        thread::spawn(move || {
            // The session is not held while the genres load.
            let found = refresh.run();
            let renewed = found.is_some();
            let kept = app.state::<Shared>().lock().keep_genre_suggestions(found);
            match kept {
                Ok(()) if renewed => emit(&app, "suggestions", ()),
                Ok(()) => {}
                Err(error) => log::warn!("genre suggestions not kept: {error}"),
            }
        });
    }
    Ok(shelf.mixes.iter().map(MixView::from).collect())
}

/// Answers with what is kept. When that is out of date, the page is told once
/// there is better.
#[tauri::command(async)]
pub fn suggested_albums<R: Runtime>(
    app: AppHandle<R>,
    shared: State<'_, Shared>,
) -> Result<Vec<AlbumView>, Failure> {
    let shelf = shared.lock().suggested_albums(SystemTime::now());
    let shelf = shelf.map_err(Failure::of)?;
    if let Some(refresh) = shelf.refresh {
        thread::spawn(move || {
            // The session is not held while the pages load.
            let found = refresh.run();
            let renewed = found.is_some();
            let kept = app.state::<Shared>().lock().keep_album_suggestions(found);
            match kept {
                Ok(()) if renewed => emit(&app, "suggestions", ()),
                Ok(()) => {}
                Err(error) => log::warn!("album suggestions not kept: {error}"),
            }
        });
    }
    Ok(shelf.albums.iter().map(AlbumView::from).collect())
}

#[tauri::command(async)]
pub fn mix(shared: State<'_, Shared>, id: String) -> Result<MixPageView, Failure> {
    let now = SystemTime::now();
    let kept = load_mix(&shared, &id, now)?;
    let cover = kept.cover().map(str::to_owned);
    let tracks = shared.lock().mix_tracks(kept, now);
    let tracks = tracks.map_err(Failure::of)?;
    let subject = MixSubject::from_key(&id);
    Ok(MixPageView::new(&subject, cover, &tracks))
}

#[tauri::command(async)]
pub fn play_mix(
    shared: State<'_, Shared>,
    id: String,
    track: Option<String>,
) -> Result<(), Failure> {
    let now = SystemTime::now();
    let from = track.as_deref().map(track_id).transpose()?;
    let kept = load_mix(&shared, &id, now)?;
    let played = shared.lock().play_mix(kept, from.as_ref(), now);
    played.map_err(Failure::of)
}

/// The name is given by the page, in the language it speaks.
#[tauri::command(async)]
pub fn keep_mix(shared: State<'_, Shared>, id: String, name: String) -> Result<(), Failure> {
    let now = SystemTime::now();
    let kept = load_mix(&shared, &id, now)?;
    let playlist = shared.lock().keep_mix(kept, &name, now);
    playlist.map(drop).map_err(Failure::of)
}

/// The session is not held while the tracks load.
fn load_mix(shared: &Shared, id: &str, now: SystemTime) -> Result<KeptMix, Failure> {
    let subject = MixSubject::from_key(id);
    let request = shared.lock().mix(&subject, now).map_err(Failure::of)?;
    request.run().map_err(Failure::of)
}
