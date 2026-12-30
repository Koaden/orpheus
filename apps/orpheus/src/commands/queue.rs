use tauri::State;

use super::{Shared, act};
use crate::failure::{Failure, track_id};
use crate::view::View;

#[tauri::command(async)]
pub fn add(shared: State<'_, Shared>, index: usize) -> Result<View, Failure> {
    act(&shared, |session| session.add(index).map(drop))
}

#[tauri::command(async)]
pub fn add_track(shared: State<'_, Shared>, track: String) -> Result<(), Failure> {
    shared
        .lock()
        .add_track(&track_id(&track)?)
        .map(drop)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn skip_to_in_queue(shared: State<'_, Shared>, position: usize) -> Result<View, Failure> {
    act(&shared, |session| session.skip_to_in_queue(position))
}

#[tauri::command(async)]
pub fn remove_from_queue(shared: State<'_, Shared>, position: usize) -> Result<(), Failure> {
    shared
        .lock()
        .remove_from_queue(position)
        .map_err(Failure::of)
}

#[tauri::command(async)]
pub fn move_in_queue(shared: State<'_, Shared>, from: usize, to: usize) -> Result<(), Failure> {
    shared.lock().move_in_queue(from, to).map_err(Failure::of)
}
