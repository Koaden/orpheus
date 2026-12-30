use std::path::{Path, PathBuf};

use orpheus_domain::{DownloadLibrary, LibraryError, Track, TrackId};
use rusqlite::{OptionalExtension, params};

use super::{SqliteLibrary, StoredTrack, unkept};

/// Not logged as events: downloads stay on their device.
impl DownloadLibrary for SqliteLibrary {
    fn downloads(&self) -> Result<Vec<Track>, LibraryError> {
        let database = self.database();
        let mut statement = database
            .prepare("SELECT payload FROM downloads ORDER BY rowid DESC")
            .map_err(unkept)?;
        let payloads = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(unkept)?;
        payloads
            .map(|payload| {
                let stored: StoredTrack =
                    serde_json::from_str(&payload.map_err(unkept)?).map_err(unkept)?;
                Ok(stored.into())
            })
            .collect()
    }

    fn downloaded_file(&self, track: &TrackId) -> Result<Option<PathBuf>, LibraryError> {
        let file = self
            .database()
            .query_row(
                "SELECT file FROM downloads WHERE track = ?1",
                [track.to_string()],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(unkept)?;
        Ok(file.map(PathBuf::from).filter(|file| file.is_file()))
    }

    fn keep_download(&mut self, track: &Track, file: &Path) -> Result<(), LibraryError> {
        let payload = serde_json::to_string(&StoredTrack::from(track)).map_err(unkept)?;
        self.database()
            .execute(
                "INSERT OR REPLACE INTO downloads VALUES (?1, ?2, ?3)",
                params![track.id().to_string(), payload, file.to_string_lossy()],
            )
            .map_err(unkept)?;
        Ok(())
    }

    fn forget_download(&mut self, track: &TrackId) -> Result<(), LibraryError> {
        self.database()
            .execute(
                "DELETE FROM downloads WHERE track = ?1",
                [track.to_string()],
            )
            .map_err(unkept)?;
        Ok(())
    }
}
