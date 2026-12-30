//! The Tauri interface, for Android and desktop.

mod commands;
mod failure;
mod platform;
mod view;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // First, so that what the other plugins do at setup is already logged.
    let logs = tauri_plugin_log::Builder::new()
        .level(log::LevelFilter::Info)
        .max_file_size(1_000_000)
        .build();
    let run = tauri::Builder::default()
        .plugin(logs)
        .plugin(platform::plugin())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::state,
            commands::search,
            commands::play,
            commands::history,
            commands::play_recent,
            commands::add,
            commands::next,
            commands::previous,
            commands::toggle_pause,
            commands::playback,
            commands::seek,
            commands::lyrics,
            #[cfg(not(target_os = "android"))]
            commands::set_volume,
            commands::set_online,
            commands::set_shuffle,
            commands::set_repeat,
            commands::playlists,
            commands::playlist,
            commands::create_playlist,
            commands::delete_playlist,
            commands::set_playlist_picture,
            commands::set_in_playlist,
            commands::like,
            commands::add_track,
            commands::play_playlist,
            commands::rename_playlist,
            commands::set_playlist_shuffle,
            commands::move_in_playlist,
            commands::skip_to_in_queue,
            commands::remove_from_queue,
            commands::move_in_queue,
            commands::downloads,
            commands::downloads_size,
            commands::remove_all_downloads,
            commands::open_source_code,
            commands::play_downloads,
            commands::download,
            commands::download_playlist,
            commands::remove_download,
            commands::remove_playlist_download,
            commands::artist,
            commands::has_artist_page,
            commands::album,
            commands::play_artist,
            commands::play_album,
            commands::set_following,
            commands::set_album_saved,
            commands::collection,
            commands::download_album,
            commands::remove_album_download,
        ])
        .run(tauri::generate_context!());
    if let Err(error) = run {
        panic!("failed to run the Orpheus app: {error}");
    }
}
