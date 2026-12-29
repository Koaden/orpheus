//! What differs between Android and the desktop.

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::{Catalog, Downloads, LyricsReader, Session, plugin, volume};

#[cfg(not(target_os = "android"))]
mod desktop;
#[cfg(not(target_os = "android"))]
pub use desktop::{Catalog, Downloads, LyricsReader, Session, plugin, volume};

/// The library's database, in the folder the system keeps for the app.
fn history<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
) -> Result<orpheus_infrastructure::SqliteLibrary, Box<dyn std::error::Error>> {
    let database = tauri::Manager::path(app).app_data_dir()?.join("orpheus.db");
    Ok(orpheus_infrastructure::SqliteLibrary::open(&database)?)
}

fn download_folder<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
) -> tauri::Result<std::path::PathBuf> {
    Ok(tauri::Manager::path(app).app_data_dir()?.join("downloads"))
}
