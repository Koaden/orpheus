use orpheus_domain::Played;
use tauri::{AppHandle, Runtime, State};

use super::{Shared, emit};
use crate::failure::{Failure, album_id, artist_id};
use crate::view::{AlbumView, ArtistView, CollectionView, RecentView, TrackView};

#[tauri::command(async)]
pub fn set_following(
    shared: State<'_, Shared>,
    id: String,
    following: bool,
) -> Result<(), Failure> {
    let id = artist_id(id)?;
    shared
        .lock()
        .set_following(&id, following)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn set_album_saved<R: Runtime>(
    app: AppHandle<R>,
    shared: State<'_, Shared>,
    id: String,
    saved: bool,
) -> Result<(), Failure> {
    let id = album_id(id)?;
    shared
        .lock()
        .set_album_saved(&id, saved)
        .map_err(Failure::of)?;
    // A saved album is no longer suggested.
    emit(&app, "suggestions", ());
    Ok(())
}

/// The playlists and albums played last, most recent first.
#[tauri::command(async)]
pub fn recent_collections(shared: State<'_, Shared>) -> Result<Vec<RecentView>, Failure> {
    let recent = shared.lock().recent_collections();
    Ok(recent
        .map_err(Failure::of)?
        .into_iter()
        .map(RecentView::from)
        .collect())
}

/// What was played, most recent first, to order the library by.
#[tauri::command(async)]
pub fn played(shared: State<'_, Shared>) -> Result<Vec<String>, Failure> {
    let played = shared.lock().played().map_err(Failure::of)?;
    Ok(played
        .into_iter()
        .map(|played| match played {
            Played::Playlist(id) => id.to_string(),
            Played::Album(album) => album.id.to_string(),
        })
        .collect())
}

/// Every track of the library, to search them.
#[tauri::command(async)]
pub fn songs(shared: State<'_, Shared>) -> Result<Vec<TrackView>, Failure> {
    let songs = shared.lock().library_songs().map_err(Failure::of)?;
    Ok(songs.iter().map(TrackView::from).collect())
}

#[tauri::command(async)]
pub fn collection(shared: State<'_, Shared>) -> Result<CollectionView, Failure> {
    let session = shared.lock();
    let artists = session.collection().artists().map_err(Failure::of)?;
    let albums = session.collection().albums().map_err(Failure::of)?;
    Ok(CollectionView {
        artists: artists.iter().map(ArtistView::from).collect(),
        albums: albums.iter().map(AlbumView::from).collect(),
    })
}
