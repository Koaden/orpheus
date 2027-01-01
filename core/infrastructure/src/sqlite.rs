//! The library's database: an append-only log of events, ready to be synced.

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use orpheus_domain::{
    AlbumId, ArtistId, Credit, Heard, HistoryError, LibraryError, Listen, ListeningHistory,
    QueueSnapshot, ResumeMemory, ResumePoint, Source, Track, TrackId, Volume, VolumeMemory,
};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::ytdlp::video_cover;

mod changes;
mod collection;
mod downloads;
mod lyrics;
mod migrations;
mod play_log;
mod playlists;
mod search_log;
mod suggestions;
mod sync;

const HOLD: &str = "INSERT OR REPLACE INTO held VALUES (1, unixepoch(), ?1)";

const APPEND_HELD: &str = "
    INSERT INTO events (device, seq, at, stamp, kind, payload)
    SELECT id,
        1 + (SELECT coalesce(max(seq), 0) FROM events WHERE events.device = device.id),
        held.at,
        max(
            held.at * 1000,
            1 + (SELECT coalesce(max(stamp), 0) FROM events WHERE events.device = device.id)
        ),
        'listened', held.payload
    FROM device, held
";

const RECENT: &str = "
    SELECT payload, max(stamp) AS last FROM events
    WHERE kind IN ('started', 'listened')
    GROUP BY payload ->> 'video_id'
    ORDER BY last DESC
    LIMIT ?1
";

const LISTENS: &str = "
    SELECT payload FROM events
    WHERE kind = 'listened'
    ORDER BY stamp DESC
    LIMIT ?1
";

/// A track as the database keeps it.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct StoredTrack {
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

#[derive(Clone, Serialize, Deserialize)]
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

#[derive(Serialize, Deserialize)]
pub(crate) struct Queued {
    tracks: Vec<StoredTrack>,
    position: usize,
    added: Vec<StoredTrack>,
    /// Missing from the queues kept before the radio's tracks were told apart.
    #[serde(default)]
    radio: Vec<String>,
}

impl From<&QueueSnapshot> for Queued {
    fn from(queue: &QueueSnapshot) -> Self {
        let stored = |tracks: &[Track]| tracks.iter().map(StoredTrack::from).collect();
        Self {
            tracks: stored(&queue.tracks),
            position: queue.position,
            added: stored(&queue.added),
            radio: queue.radio.iter().map(ToString::to_string).collect(),
        }
    }
}

impl From<Queued> for QueueSnapshot {
    fn from(queued: Queued) -> Self {
        let tracks = |stored: Vec<StoredTrack>| stored.into_iter().map(Track::from).collect();
        Self {
            tracks: tracks(queued.tracks),
            position: queued.position,
            added: tracks(queued.added),
            radio: queued
                .radio
                .iter()
                .filter_map(|id| TrackId::parse(id))
                .collect(),
        }
    }
}

/// Everything kept between launches. Clones share the one connection.
#[derive(Clone)]
pub struct SqliteLibrary {
    database: Arc<Mutex<Connection>>,
}

impl SqliteLibrary {
    /// Opens or creates the database, brings it up to date, and records the listen a killed app left behind.
    pub fn open(path: &Path) -> Result<Self, HistoryError> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(failed)?;
        }
        let mut database = Connection::open(path).map_err(failed)?;
        migrations::migrate(&mut database, path)?;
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
    fn record_start(&mut self, track: &Track) -> Result<(), HistoryError> {
        self.append("started", &StoredTrack::from(track))
            .map_err(failed)
    }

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
        let tracks: Vec<StoredTrack> = self.logged(RECENT, limit)?;
        Ok(tracks.into_iter().map(Track::from).collect())
    }

    fn listens(&self, limit: usize) -> Result<Vec<Heard>, HistoryError> {
        let listened: Vec<Listened> = self.logged(LISTENS, limit)?;
        Ok(listened
            .into_iter()
            .map(|listened| Heard {
                track: listened.track.into(),
                listened: Duration::from_millis(listened.listened_ms),
            })
            .collect())
    }
}

impl SqliteLibrary {
    /// The payloads of a query on the events of what was heard.
    fn logged<T: serde::de::DeserializeOwned>(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<T>, HistoryError> {
        let database = self.database();
        let mut statement = database.prepare(query).map_err(failed)?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let payloads = statement
            .query_map([limit], |row| row.get::<_, String>(0))
            .map_err(failed)?;
        payloads
            .map(|payload| serde_json::from_str(&payload.map_err(failed)?).map_err(failed))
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
        Ok(percent.and_then(|value| readable("volume", value.parse()).map(Volume::new)))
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

impl SqliteLibrary {
    fn setting(&self, name: &str) -> Result<Option<String>, LibraryError> {
        self.database()
            .query_row(
                "SELECT value FROM settings WHERE name = ?1",
                [name],
                |row| row.get(0),
            )
            .optional()
            .map_err(unkept)
    }

    fn keep_setting(&self, name: &str, value: &str) -> Result<(), LibraryError> {
        self.database()
            .execute(
                "INSERT OR REPLACE INTO settings VALUES (?1, ?2)",
                [name, value],
            )
            .map_err(unkept)?;
        Ok(())
    }
}

impl ResumeMemory for SqliteLibrary {
    fn remembered_resume_point(&self) -> Result<Option<ResumePoint>, LibraryError> {
        let resumed = self
            .setting("resume")?
            .and_then(|value| readable("resume point", serde_json::from_str::<Resumed>(&value)));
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
        self.keep_setting("resume", &value)
    }

    fn remembered_queue(&self) -> Result<Option<QueueSnapshot>, LibraryError> {
        let queued = self
            .setting("queue")?
            .and_then(|value| readable("queue", serde_json::from_str::<Queued>(&value)));
        Ok(queued.map(QueueSnapshot::from))
    }

    fn remember_queue(&mut self, queue: &QueueSnapshot) -> Result<(), LibraryError> {
        let value = serde_json::to_string(&Queued::from(queue)).map_err(unkept)?;
        self.keep_setting("queue", &value)
    }
}

/// A stored value this app cannot read is as good as none.
fn readable<T, E: std::fmt::Display>(what: &str, read: Result<T, E>) -> Option<T> {
    read.map_err(|error| log::warn!("unreadable {what}: {error}"))
        .ok()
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
