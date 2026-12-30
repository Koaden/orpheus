//! The library's database: an append-only log of events, ready to be synced.

use std::fs;
use std::path::Path;
use std::time::Duration;

use orpheus_domain::{HistoryError, Listen, ListeningHistory, Source, Track};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::ytdlp::video_cover;

/// An event is identified by its device and its number there.
const SCHEMA: &str = "
    BEGIN;
    CREATE TABLE IF NOT EXISTS device (id TEXT NOT NULL);
    INSERT INTO device SELECT lower(hex(randomblob(16)))
        WHERE NOT EXISTS (SELECT 1 FROM device);
    CREATE TABLE IF NOT EXISTS events (
        device TEXT NOT NULL,
        seq INTEGER NOT NULL,
        at INTEGER NOT NULL,
        kind TEXT NOT NULL,
        payload TEXT NOT NULL,
        PRIMARY KEY (device, seq)
    );
    CREATE TABLE IF NOT EXISTS held (
        one INTEGER PRIMARY KEY CHECK (one = 1),
        at INTEGER NOT NULL,
        payload TEXT NOT NULL
    );
    PRAGMA user_version = 1;
    COMMIT;
";

const HOLD: &str = "INSERT OR REPLACE INTO held VALUES (1, unixepoch(), ?1)";

const APPEND_HELD: &str = "
    INSERT INTO events (device, seq, at, kind, payload)
    SELECT id,
        1 + (SELECT coalesce(max(seq), 0) FROM events WHERE events.device = device.id),
        held.at, 'listened', held.payload
    FROM device, held
";

const RECENT: &str = "
    SELECT payload, max(rowid) AS last FROM events
    WHERE kind = 'listened'
    GROUP BY payload ->> 'video_id'
    ORDER BY last DESC
    LIMIT ?1
";

/// The payload of a `listened` event.
#[derive(Serialize, Deserialize)]
struct Listened {
    video_id: String,
    title: String,
    artist: String,
    seconds: Option<u64>,
    listened_ms: u64,
    /// Missing from the events written before covers were kept.
    cover: Option<String>,
}

impl From<&Listen> for Listened {
    fn from(listen: &Listen) -> Self {
        let Source::YouTube { video_id } = &listen.track.source;
        Self {
            video_id: video_id.clone(),
            title: listen.track.title.clone(),
            artist: listen.track.artist.clone(),
            seconds: listen.track.duration.map(|duration| duration.as_secs()),
            listened_ms: u64::try_from(listen.listened.as_millis()).unwrap_or(u64::MAX),
            cover: listen.track.cover.clone(),
        }
    }
}

impl From<Listened> for Track {
    fn from(listened: Listened) -> Self {
        let source = Source::YouTube {
            video_id: listened.video_id,
        };
        let duration = listened.seconds.map(Duration::from_secs);
        let cover = listened.cover.unwrap_or_else(|| video_cover(&source));
        Self::new(listened.title, listened.artist, duration, source).with_cover(cover)
    }
}

pub struct SqliteListeningHistory {
    database: Connection,
}

impl SqliteListeningHistory {
    /// Opens or creates the database, and records the listen a killed app left behind.
    pub fn open(path: &Path) -> Result<Self, HistoryError> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(failed)?;
        }
        let database = Connection::open(path).map_err(failed)?;
        database.execute_batch(SCHEMA).map_err(failed)?;
        let mut history = Self { database };
        history.append_held(None)?;
        Ok(history)
    }

    /// Moves the held listen to the log, after replacing it if told to.
    fn append_held(&mut self, listen: Option<&Listen>) -> Result<(), HistoryError> {
        let payload = listen.map(payload).transpose()?;
        let transaction = self.database.transaction().map_err(failed)?;
        if let Some(payload) = payload {
            transaction.execute(HOLD, [payload]).map_err(failed)?;
        }
        transaction.execute(APPEND_HELD, []).map_err(failed)?;
        transaction
            .execute("DELETE FROM held", [])
            .map_err(failed)?;
        transaction.commit().map_err(failed)
    }
}

impl ListeningHistory for SqliteListeningHistory {
    fn record(&mut self, listen: &Listen) -> Result<(), HistoryError> {
        self.append_held(Some(listen))
    }

    fn hold(&mut self, listen: &Listen) -> Result<(), HistoryError> {
        self.database
            .execute(HOLD, [payload(listen)?])
            .map_err(failed)?;
        Ok(())
    }

    fn recent_tracks(&self, limit: usize) -> Result<Vec<Track>, HistoryError> {
        let mut statement = self.database.prepare(RECENT).map_err(failed)?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let payloads = statement
            .query_map([limit], |row| row.get::<_, String>(0))
            .map_err(failed)?;
        payloads
            .map(|payload| {
                let listened: Listened =
                    serde_json::from_str(&payload.map_err(failed)?).map_err(failed)?;
                Ok(listened.into())
            })
            .collect()
    }
}

fn payload(listen: &Listen) -> Result<String, HistoryError> {
    serde_json::to_string(&Listened::from(listen)).map_err(failed)
}

fn failed(error: impl std::fmt::Display) -> HistoryError {
    HistoryError(error.to_string())
}
