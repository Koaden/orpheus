//! The library's database: an append-only log of events, ready to be synced.

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use orpheus_domain::{
    AlbumId, ArtistId, Credit, HistoryError, LibraryError, Listen, ListeningHistory, ResumeMemory,
    ResumePoint, Source, Track, Volume, VolumeMemory,
};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::ytdlp::video_cover;

mod collection;
mod downloads;
mod lyrics;
mod playlists;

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
    CREATE TABLE IF NOT EXISTS settings (name TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS playlists (id TEXT PRIMARY KEY, name TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS playlist_shuffles (playlist TEXT PRIMARY KEY);
    CREATE TABLE IF NOT EXISTS playlist_pictures (
        playlist TEXT PRIMARY KEY,
        picture TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS playlist_tracks (
        playlist TEXT NOT NULL,
        track TEXT NOT NULL,
        payload TEXT NOT NULL,
        PRIMARY KEY (playlist, track)
    );
    CREATE TABLE IF NOT EXISTS downloads (
        track TEXT PRIMARY KEY,
        payload TEXT NOT NULL,
        file TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS lyrics (track TEXT PRIMARY KEY, payload TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS collection (
        kind TEXT NOT NULL,
        id TEXT NOT NULL,
        payload TEXT NOT NULL,
        PRIMARY KEY (kind, id)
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

/// A track as the database keeps it.
#[derive(Serialize, Deserialize)]
struct StoredTrack {
    video_id: String,
    title: String,
    artist: String,
    seconds: Option<u64>,
    /// Missing from the events written before covers were kept.
    cover: Option<String>,
    artist_id: Option<String>,
    #[serde(default)]
    credits: Vec<StoredCredit>,
    album: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct StoredCredit {
    name: String,
    artist_id: Option<String>,
}

impl From<&Track> for StoredTrack {
    fn from(track: &Track) -> Self {
        let Source::YouTube { video_id } = track.source();
        Self {
            video_id: video_id.clone(),
            title: track.title.clone(),
            artist: track.artist.clone(),
            seconds: track.duration.map(|duration| duration.as_secs()),
            cover: track.cover.clone(),
            artist_id: track.artist_id.as_ref().map(ToString::to_string),
            credits: track
                .credits
                .iter()
                .map(|credit| StoredCredit {
                    name: credit.name.clone(),
                    artist_id: credit.artist_id.as_ref().map(ToString::to_string),
                })
                .collect(),
            album: track.album.as_ref().map(ToString::to_string),
        }
    }
}

impl From<StoredTrack> for Track {
    fn from(stored: StoredTrack) -> Self {
        let source = Source::YouTube {
            video_id: stored.video_id,
        };
        let duration = stored.seconds.map(Duration::from_secs);
        let cover = stored.cover.unwrap_or_else(|| video_cover(&source));
        let mut track = Self::new(stored.title, stored.artist, duration, source).with_cover(cover);
        track.artist_id = stored.artist_id.and_then(ArtistId::new);
        track.credits = stored
            .credits
            .into_iter()
            .map(|credit| Credit {
                name: credit.name,
                artist_id: credit.artist_id.and_then(ArtistId::new),
            })
            .collect();
        track.album = stored.album.and_then(AlbumId::new);
        track
    }
}

/// The payload of a `listened` event.
#[derive(Serialize, Deserialize)]
struct Listened {
    #[serde(flatten)]
    track: StoredTrack,
    listened_ms: u64,
}

impl From<&Listen> for Listened {
    fn from(listen: &Listen) -> Self {
        Self {
            track: (&listen.track).into(),
            listened_ms: u64::try_from(listen.listened.as_millis()).unwrap_or(u64::MAX),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Resumed {
    #[serde(flatten)]
    track: StoredTrack,
    position_ms: u64,
}

/// Everything kept between launches. Clones share the one connection.
#[derive(Clone)]
pub struct SqliteLibrary {
    database: Arc<Mutex<Connection>>,
}

impl SqliteLibrary {
    /// Opens or creates the database, and records the listen a killed app left behind.
    pub fn open(path: &Path) -> Result<Self, HistoryError> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(failed)?;
        }
        let database = Connection::open(path).map_err(failed)?;
        database.execute_batch(SCHEMA).map_err(failed)?;
        let mut library = Self {
            database: Arc::new(Mutex::new(database)),
        };
        library.append_held(None)?;
        Ok(library)
    }

    /// A panic elsewhere leaves no transaction half done, so the connection stays usable.
    fn database(&self) -> MutexGuard<'_, Connection> {
        self.database.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Moves the held listen to the log, after replacing it if told to.
    fn append_held(&mut self, listen: Option<&Listen>) -> Result<(), HistoryError> {
        let payload = listen.map(payload).transpose()?;
        let mut database = self.database();
        let transaction = database.transaction().map_err(failed)?;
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

impl ListeningHistory for SqliteLibrary {
    fn record(&mut self, listen: &Listen) -> Result<(), HistoryError> {
        self.append_held(Some(listen))
    }

    fn hold(&mut self, listen: &Listen) -> Result<(), HistoryError> {
        self.database()
            .execute(HOLD, [payload(listen)?])
            .map_err(failed)?;
        Ok(())
    }

    fn recent_tracks(&self, limit: usize) -> Result<Vec<Track>, HistoryError> {
        let database = self.database();
        let mut statement = database.prepare(RECENT).map_err(failed)?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let payloads = statement
            .query_map([limit], |row| row.get::<_, String>(0))
            .map_err(failed)?;
        payloads
            .map(|payload| {
                let listened: Listened =
                    serde_json::from_str(&payload.map_err(failed)?).map_err(failed)?;
                Ok(listened.track.into())
            })
            .collect()
    }
}

impl VolumeMemory for SqliteLibrary {
    fn remembered_volume(&self) -> Result<Option<Volume>, LibraryError> {
        let percent = self
            .database()
            .query_row(
                "SELECT value FROM settings WHERE name = 'volume'",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(unkept)?;
        Ok(percent.and_then(|value| value.parse().ok().map(Volume::new)))
    }

    fn remember_volume(&mut self, volume: Volume) -> Result<(), LibraryError> {
        self.database()
            .execute(
                "INSERT OR REPLACE INTO settings VALUES ('volume', ?1)",
                [volume.percent().to_string()],
            )
            .map_err(unkept)?;
        Ok(())
    }
}

impl ResumeMemory for SqliteLibrary {
    fn remembered_resume_point(&self) -> Result<Option<ResumePoint>, LibraryError> {
        let kept = self
            .database()
            .query_row(
                "SELECT value FROM settings WHERE name = 'resume'",
                [],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(unkept)?;
        let resumed = kept.and_then(|value| serde_json::from_str::<Resumed>(&value).ok());
        Ok(resumed.map(|resumed| {
            ResumePoint::new(
                resumed.track.into(),
                Duration::from_millis(resumed.position_ms),
            )
        }))
    }

    fn remember_resume_point(&mut self, point: &ResumePoint) -> Result<(), LibraryError> {
        let resumed = Resumed {
            track: point.track().into(),
            position_ms: u64::try_from(point.position().as_millis()).unwrap_or(u64::MAX),
        };
        let value = serde_json::to_string(&resumed).map_err(unkept)?;
        self.database()
            .execute(
                "INSERT OR REPLACE INTO settings VALUES ('resume', ?1)",
                [value],
            )
            .map_err(unkept)?;
        Ok(())
    }
}

fn payload(listen: &Listen) -> Result<String, HistoryError> {
    serde_json::to_string(&Listened::from(listen)).map_err(failed)
}

fn failed(error: impl std::fmt::Display) -> HistoryError {
    HistoryError(error.to_string())
}

fn unkept(error: impl std::fmt::Display) -> LibraryError {
    LibraryError(error.to_string())
}
