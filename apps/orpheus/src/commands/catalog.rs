use orpheus_domain::{Discography, SearchPick};
use tauri::State;

use super::{Shared, act};
use crate::failure::{Failure, album_id, artist_id};
use crate::platform::Catalog;
use crate::view::{AlbumPageView, ArtistPageView, PickView, View};

#[tauri::command(async)]
pub fn search(shared: State<'_, Shared>, query: String) -> Result<View, Failure> {
    act(&shared, |session| session.search(&query))
}

/// What was picked from searches, most recent first.
#[tauri::command(async)]
pub fn recent_searches(shared: State<'_, Shared>) -> Result<Vec<PickView>, Failure> {
    let session = shared.lock();
    let picked = session.recent_searches().map_err(Failure::of)?;
    let tracks: Vec<_> = picked
        .iter()
        .filter_map(|pick| match pick {
            SearchPick::Track(track) => Some(track.clone()),
            _ => None,
        })
        .collect();
    session.get_ready(&tracks);
    Ok(picked.iter().map(PickView::from).collect())
}

#[tauri::command(async)]
pub fn pick_artist(shared: State<'_, Shared>, id: String) -> Result<(), Failure> {
    let id = artist_id(id)?;
    shared.lock().pick_artist(&id).map_err(Failure::of)
}

#[tauri::command(async)]
pub fn pick_album(shared: State<'_, Shared>, id: String) -> Result<(), Failure> {
    let id = album_id(id)?;
    shared.lock().pick_album(&id).map_err(Failure::of)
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
