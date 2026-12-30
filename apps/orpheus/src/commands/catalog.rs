use orpheus_domain::Discography;
use tauri::State;

use super::{Shared, act};
use crate::failure::{Failure, album_id, artist_id};
use crate::platform::Catalog;
use crate::view::{AlbumPageView, ArtistPageView, View};

#[tauri::command(async)]
pub fn search(shared: State<'_, Shared>, query: String) -> Result<View, Failure> {
    act(&shared, |session| session.search(&query))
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
