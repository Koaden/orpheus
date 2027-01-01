//! Brings a database, however old, to the schema this app reads.

use std::fs;
use std::path::Path;

use orpheus_domain::HistoryError;
use rusqlite::Connection;

use super::failed;

/// The schema each version added. A step that has shipped is never edited: add one.
///
/// Version 1 was stamped on every schema from before this list, whatever tables it then
/// held, so version 2 creates each of them again where missing.
const MIGRATIONS: &[(u32, &str)] = &[(2, BASELINE), (3, PLAYLIST_MIXES), (4, SYNC)];

/// Events get a stamp that orders them across devices. Those already there keep the
/// order they were written in, even where the clock went backwards.
const SYNC: &str = "
    ALTER TABLE events ADD COLUMN stamp INTEGER NOT NULL DEFAULT 0;
    WITH timed AS (
        SELECT rowid AS event, max(at) OVER (ORDER BY rowid) AS second FROM events
    ), stamped AS (
        SELECT event,
            second * 1000 + row_number() OVER (PARTITION BY second ORDER BY event) AS stamp
        FROM timed
    )
    UPDATE events SET stamp = stamped.stamp FROM stamped WHERE events.rowid = stamped.event;
    CREATE INDEX events_stamp ON events (stamp);
    CREATE TABLE peers (
        id TEXT PRIMARY KEY,
        kind TEXT NOT NULL,
        key BLOB NOT NULL,
        synced INTEGER
    );
";

const PLAYLIST_MIXES: &str = "
    CREATE TABLE playlist_mixes (
        playlist TEXT PRIMARY KEY,
        subject TEXT NOT NULL,
        cover TEXT
    );
";

/// An event is identified by its device and its number there.
const BASELINE: &str = "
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
";

/// Runs the steps the database lacks, after copying it aside if it holds anything.
pub fn migrate(database: &mut Connection, path: &Path) -> Result<(), HistoryError> {
    let version: u32 = database
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(failed)?;
    let latest = MIGRATIONS.last().map_or(0, |&(version, _)| version);
    if version > latest {
        return Err(HistoryError(format!(
            "the database is at version {version}, from a newer app than this one"
        )));
    }
    if version > 0 && version < latest {
        back_up(database, path, version)?;
    }
    for &(step, sql) in MIGRATIONS.iter().filter(|&&(step, _)| step > version) {
        let transaction = database.transaction().map_err(failed)?;
        transaction.execute_batch(sql).map_err(failed)?;
        transaction
            .pragma_update(None, "user_version", step)
            .map_err(failed)?;
        transaction.commit().map_err(failed)?;
    }
    Ok(())
}

/// Copies the database next to itself, named after the version it was at.
fn back_up(database: &Connection, path: &Path, version: u32) -> Result<(), HistoryError> {
    let copy = path.with_extension(format!("v{version}.bak"));
    // A copy left by a migration that failed is older than the database: replace it.
    if copy.exists() {
        fs::remove_file(&copy).map_err(failed)?;
    }
    database
        .execute("VACUUM INTO ?1", [copy.to_string_lossy()])
        .map_err(failed)?;
    Ok(())
}
