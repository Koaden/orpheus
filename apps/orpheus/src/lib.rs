//! The Tauri interface, for Android and desktop.

mod commands;
mod view;

#[cfg(target_os = "android")]
#[path = "android.rs"]
mod platform;

#[cfg(not(target_os = "android"))]
#[path = "desktop.rs"]
mod platform;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(platform::plugin())
        .invoke_handler(tauri::generate_handler![
            commands::state,
            commands::search,
            commands::play,
            commands::play_from,
            commands::add,
            commands::next,
            commands::previous,
            commands::toggle_pause,
            commands::stop,
            commands::set_shuffle,
            commands::set_repeat_one,
            commands::set_end_of_queue,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run the Orpheus app");
}
