//! What differs between Android and the desktop.

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::{Session, plugin, volume};

#[cfg(not(target_os = "android"))]
mod desktop;
#[cfg(not(target_os = "android"))]
pub use desktop::{Session, plugin, volume};

/// The library's database, in the folder the system keeps for the app.
fn history<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
) -> Result<orpheus_infrastructure::SqliteListeningHistory, Box<dyn std::error::Error>> {
    let database = tauri::Manager::path(app).app_data_dir()?.join("orpheus.db");
    Ok(orpheus_infrastructure::SqliteListeningHistory::open(
        &database,
    )?)
}
