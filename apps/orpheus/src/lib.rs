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
            commands::playback::state,
            commands::catalog::search,
            commands::playback::play,
            commands::playback::history,
            commands::playback::play_recent,
            commands::playback::play_picked,
            commands::catalog::recent_searches,
            commands::catalog::pick_artist,
            commands::catalog::pick_album,
            commands::queue::add,
            commands::playback::next,
            commands::playback::previous,
            commands::playback::toggle_pause,
            commands::playback::playback,
            commands::playback::seek,
            commands::lyrics::lyrics,
            #[cfg(not(target_os = "android"))]
            commands::playback::set_volume,
            commands::playback::set_online,
            commands::playback::set_shuffle,
            commands::playback::set_repeat,
            commands::playlists::playlists,
            commands::playlists::playlist,
            commands::playlists::create_playlist,
            commands::playlists::delete_playlist,
            commands::playlists::set_playlist_picture,
            commands::playlists::set_in_playlist,
            commands::playlists::like,
            commands::queue::add_track,
            commands::playback::play_playlist,
            commands::playlists::rename_playlist,
            commands::playlists::set_playlist_shuffle,
            commands::playlists::move_in_playlist,
            commands::queue::skip_to_in_queue,
            commands::queue::remove_from_queue,
            commands::queue::move_in_queue,
            commands::downloads::downloads,
            commands::downloads::downloads_size,
            commands::downloads::remove_all_downloads,
            commands::open_source_code,
            commands::playback::play_downloads,
            commands::downloads::download,
            commands::downloads::download_playlist,
            commands::downloads::remove_download,
            commands::downloads::remove_playlist_download,
            commands::catalog::artist,
            commands::catalog::has_artist_page,
            commands::catalog::album,
            commands::playback::play_artist,
            commands::playback::play_album,
            commands::collection::set_following,
            commands::collection::set_album_saved,
            commands::collection::collection,
            commands::collection::played,
            commands::collection::songs,
            commands::playback::play_song,
            commands::collection::recent_collections,
            commands::downloads::download_album,
            commands::downloads::remove_album_download,
            commands::suggestions::suggested_mixes,
            commands::suggestions::suggested_albums,
            commands::suggestions::mix,
            commands::suggestions::play_mix,
            commands::suggestions::keep_mix,
            commands::sync::devices,
            commands::sync::pairing_code,
            commands::sync::offer_pairing,
            commands::sync::cancel_pairing,
            commands::sync::join_pairing,
            commands::sync::forget_device,
            commands::sync::sync_now,
            commands::sync::offer,
            commands::sync::devices_around,
            commands::sync::listen_here,
            commands::sync::send_to,
        ])
        .run(tauri::generate_context!());
    if let Err(error) = run {
        panic!("failed to run the Orpheus app: {error}");
    }
}
