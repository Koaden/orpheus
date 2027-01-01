//! What changes the playlists and the collection. Each change is an event of the log, so
//! that replaying the log in order builds the same library.

use orpheus_domain::{LibraryError, PlaylistId, Track};
use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::collection::{ALBUM, ARTIST, StoredAlbum, StoredArtist};
use super::{SqliteLibrary, StoredTrack, unkept};

/// Appends an event of this device, later than any it knows of.
const APPEND: &str = "
    INSERT INTO events (device, seq, at, stamp, kind, payload)
    SELECT id,
        1 + (SELECT coalesce(max(seq), 0) FROM events WHERE events.device = device.id),
        unixepoch(),
        max(
            CAST(unixepoch('subsec') * 1000 AS INTEGER),
            1 + (SELECT coalesce(max(stamp), 0) FROM events)
        ),
        ?1, ?2
    FROM device
";

/// Written to the log as `{ kind, payload }`: what is there is never renamed.
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", content = "payload", rename_all = "snake_case")]
pub(super) enum Change {
    PlaylistCreated {
        playlist: String,
        name: String,
    },
    PlaylistDeleted {
        playlist: String,
    },
    PlaylistRenamed {
        playlist: String,
        name: String,
    },
    PlaylistShuffleSet {
        playlist: String,
        shuffled: bool,
    },
    PlaylistPictureSet {
        playlist: String,
        picture: String,
    },
    PlaylistPictureRemoved {
        playlist: String,
    },
    PlaylistMixSet {
        playlist: String,
        subject: String,
        cover: Option<String>,
    },
    TrackAdded {
        playlist: String,
        track: StoredTrack,
    },
    TrackRemoved {
        playlist: String,
        track: String,
    },
    TrackMoved {
        playlist: String,
        track: String,
        to: usize,
    },
    ArtistFollowed(StoredArtist),
    ArtistUnfollowed {
        id: String,
    },
    AlbumSaved(StoredAlbum),
    AlbumRemoved {
        id: String,
    },
}

impl Change {
    /// How many rows it changed: none when it has nothing left to apply to.
    fn apply(&self, database: &Connection) -> rusqlite::Result<usize> {
        match self {
            Self::PlaylistCreated { playlist, name } => database.execute(
                "INSERT OR IGNORE INTO playlists VALUES (?1, ?2)",
                [playlist, name],
            ),
            Self::PlaylistDeleted { playlist } => {
                for table in [
                    "playlist_tracks",
                    "playlist_pictures",
                    "playlist_shuffles",
                    "playlist_mixes",
                ] {
                    let delete = format!("DELETE FROM {table} WHERE playlist = ?1");
                    database.execute(&delete, [playlist])?;
                }
                database.execute("DELETE FROM playlists WHERE id = ?1", [playlist])
            }
            Self::PlaylistRenamed { playlist, name } => database.execute(
                "UPDATE playlists SET name = ?2 WHERE id = ?1 AND name <> ?2",
                [playlist, name],
            ),
            Self::PlaylistShuffleSet {
                playlist,
                shuffled: true,
            } => database.execute(
                "INSERT OR IGNORE INTO playlist_shuffles
                    SELECT ?1 WHERE ?1 = ?2 OR EXISTS (SELECT 1 FROM playlists WHERE id = ?1)",
                params![playlist, PlaylistId::liked().to_string()],
            ),
            Self::PlaylistShuffleSet {
                playlist,
                shuffled: false,
            } => database.execute(
                "DELETE FROM playlist_shuffles WHERE playlist = ?1",
                [playlist],
            ),
            Self::PlaylistPictureSet { playlist, picture } => database.execute(
                "INSERT OR REPLACE INTO playlist_pictures
                    SELECT ?1, ?2 WHERE EXISTS (SELECT 1 FROM playlists WHERE id = ?1)",
                [playlist, picture],
            ),
            Self::PlaylistPictureRemoved { playlist } => database.execute(
                "DELETE FROM playlist_pictures WHERE playlist = ?1",
                [playlist],
            ),
            Self::PlaylistMixSet {
                playlist,
                subject,
                cover,
            } => database.execute(
                "INSERT OR REPLACE INTO playlist_mixes
                    SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM playlists WHERE id = ?1)",
                params![playlist, subject, cover],
            ),
            Self::TrackAdded { playlist, track } => add_track(database, playlist, track),
            Self::TrackRemoved { playlist, track } => database.execute(
                "DELETE FROM playlist_tracks WHERE playlist = ?1 AND track = ?2",
                [playlist, track],
            ),
            Self::TrackMoved {
                playlist,
                track,
                to,
            } => reorder(database, playlist, track, *to),
            Self::ArtistFollowed(artist) => keep(database, ARTIST, artist.id(), artist),
            Self::ArtistUnfollowed { id } => drop_kept(database, ARTIST, id),
            Self::AlbumSaved(album) => keep(database, ALBUM, album.id(), album),
            Self::AlbumRemoved { id } => drop_kept(database, ALBUM, id),
        }
    }
}

impl SqliteLibrary {
    /// Appends an event and applies it to the state tables, or neither.
    pub(super) fn change(&mut self, change: &Change) -> Result<(), LibraryError> {
        let mut logged = serde_json::to_value(change).map_err(unkept)?;
        let payload = logged["payload"].take().to_string();
        let kind = logged["kind"].as_str().unwrap_or_default();
        let mut database = self.database();
        let transaction = database.transaction().map_err(unkept)?;
        // A change of nothing is not an event.
        if change.apply(&transaction).map_err(unkept)? > 0 {
            transaction
                .execute(APPEND, [kind, &payload])
                .map_err(unkept)?;
        }
        transaction.commit().map_err(unkept)
    }

    /// Appends an event that is all there is to keep, with no state to bring up to date.
    pub(super) fn append(
        &mut self,
        kind: &str,
        payload: &impl Serialize,
    ) -> Result<(), LibraryError> {
        let payload = json(payload).map_err(unkept)?;
        self.database()
            .execute(APPEND, [kind, &payload])
            .map_err(unkept)?;
        Ok(())
    }
}

/// Builds the state tables again from the whole log, as when events of another device
/// come in between those already applied.
pub(super) fn replay(transaction: &Transaction) -> rusqlite::Result<()> {
    transaction.execute_batch(
        "DELETE FROM playlists;
        DELETE FROM playlist_shuffles;
        DELETE FROM playlist_pictures;
        DELETE FROM playlist_mixes;
        DELETE FROM playlist_tracks;
        DELETE FROM collection;",
    )?;
    let mut statement = transaction.prepare(
        "SELECT kind, payload FROM events
        WHERE kind NOT IN ('started', 'listened', 'played', 'picked')
        ORDER BY stamp, device, seq",
    )?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let (kind, payload): (String, String) = (row.get(0)?, row.get(1)?);
        match logged(&kind, &payload) {
            Ok(change) => {
                change.apply(transaction)?;
            }
            // Written by a later version: kept in the log, for when this one knows it.
            Err(error) => log::warn!("event {kind} not applied: {error}"),
        }
    }
    Ok(())
}

/// Whether the event changes the library, rather than only telling what was listened to.
pub(super) fn changes_library(kind: &str, payload: &str) -> bool {
    logged(kind, payload).is_ok()
}

fn logged(kind: &str, payload: &str) -> serde_json::Result<Change> {
    let payload: Value = serde_json::from_str(payload)?;
    serde_json::from_value(serde_json::json!({ "kind": kind, "payload": payload }))
}

fn add_track(
    database: &Connection,
    playlist: &str,
    track: &StoredTrack,
) -> rusqlite::Result<usize> {
    let kept = json(track)?;
    database.execute(
        "INSERT OR IGNORE INTO playlist_tracks
            SELECT ?1, ?2, ?3
            WHERE ?1 = ?4 OR EXISTS (SELECT 1 FROM playlists WHERE id = ?1)",
        params![
            playlist,
            Track::from(track.clone()).id().to_string(),
            kept,
            PlaylistId::liked().to_string()
        ],
    )
}

fn keep(
    database: &Connection,
    kind: &str,
    id: &str,
    stored: &impl Serialize,
) -> rusqlite::Result<usize> {
    database.execute(
        "INSERT OR IGNORE INTO collection VALUES (?1, ?2, ?3)",
        [kind, id, &json(stored)?],
    )
}

fn drop_kept(database: &Connection, kind: &str, id: &str) -> rusqlite::Result<usize> {
    database.execute(
        "DELETE FROM collection WHERE kind = ?1 AND id = ?2",
        [kind, id],
    )
}

/// Through a value, which orders the keys as the log does.
fn json(stored: &impl Serialize) -> rusqlite::Result<String> {
    serde_json::to_value(stored)
        .map(|value| value.to_string())
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(error.into()))
}

/// The tracks are kept in the order of their rows, which are written again.
fn reorder(
    database: &Connection,
    playlist: &str,
    track: &str,
    to: usize,
) -> rusqlite::Result<usize> {
    let mut statement = database
        .prepare("SELECT track, payload FROM playlist_tracks WHERE playlist = ?1 ORDER BY rowid")?;
    let mut rows = statement
        .query_map([playlist], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let Some(from) = rows.iter().position(|(kept, _)| kept == track) else {
        return Ok(0);
    };
    let to = to.min(rows.len() - 1);
    if from == to {
        return Ok(0);
    }
    let moved = rows.remove(from);
    rows.insert(to, moved);
    database.execute(
        "DELETE FROM playlist_tracks WHERE playlist = ?1",
        [playlist],
    )?;
    let mut insert = database.prepare("INSERT INTO playlist_tracks VALUES (?1, ?2, ?3)")?;
    for (track, payload) in &rows {
        insert.execute([playlist, track.as_str(), payload.as_str()])?;
    }
    Ok(rows.len())
}
