use std::time::Duration;

use orpheus_domain::{
    LibraryError, LyricLine, Lyrics, LyricsLibrary, PlainLyrics, SyncedLyrics, TrackId,
};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use super::{SqliteLibrary, unkept};

/// Lyrics as the database keeps them.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum StoredLyrics {
    Synced(Vec<(u64, String)>),
    Plain(String),
    Instrumental,
}

impl From<&Lyrics> for StoredLyrics {
    fn from(lyrics: &Lyrics) -> Self {
        match lyrics {
            Lyrics::Synced(synced) => Self::Synced(
                synced
                    .lines()
                    .iter()
                    .map(|line| {
                        let at = u64::try_from(line.at.as_millis()).unwrap_or(u64::MAX);
                        (at, line.text.clone())
                    })
                    .collect(),
            ),
            Lyrics::Plain(plain) => Self::Plain(plain.text().to_owned()),
            Lyrics::Instrumental => Self::Instrumental,
        }
    }
}

impl StoredLyrics {
    /// None for what no lyrics can be made of.
    fn read(self) -> Option<Lyrics> {
        match self {
            Self::Synced(lines) => {
                let lines = lines.into_iter().map(|(at, text)| LyricLine {
                    at: Duration::from_millis(at),
                    text,
                });
                SyncedLyrics::new(lines.collect()).map(Lyrics::Synced)
            }
            Self::Plain(text) => PlainLyrics::new(&text).map(Lyrics::Plain),
            Self::Instrumental => Some(Lyrics::Instrumental),
        }
    }
}

/// Kept with the downloads, so not logged as events either.
impl LyricsLibrary for SqliteLibrary {
    fn lyrics(&self, track: &TrackId) -> Result<Option<Lyrics>, LibraryError> {
        let payload = self
            .database()
            .query_row(
                "SELECT payload FROM lyrics WHERE track = ?1",
                [track.to_string()],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(unkept)?;
        let stored = payload
            .map(|payload| serde_json::from_str::<StoredLyrics>(&payload))
            .transpose()
            .map_err(unkept)?;
        Ok(stored.and_then(StoredLyrics::read))
    }

    fn keep_lyrics(&mut self, track: &TrackId, lyrics: &Lyrics) -> Result<(), LibraryError> {
        let payload = serde_json::to_string(&StoredLyrics::from(lyrics)).map_err(unkept)?;
        self.database()
            .execute(
                "INSERT OR REPLACE INTO lyrics VALUES (?1, ?2)",
                params![track.to_string(), payload],
            )
            .map_err(unkept)?;
        Ok(())
    }

    fn forget_lyrics(&mut self, track: &TrackId) -> Result<(), LibraryError> {
        self.database()
            .execute("DELETE FROM lyrics WHERE track = ?1", [track.to_string()])
            .map_err(unkept)?;
        Ok(())
    }
}
