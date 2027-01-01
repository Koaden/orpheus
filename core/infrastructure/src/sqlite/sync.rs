//! What syncing reads and writes: the log as a whole, and the devices paired.

use orpheus_domain::{
    DeviceId, DeviceKind, DeviceRegistry, Event, EventLog, LibraryError, Merged, PairedDevice,
    SyncKey, VersionVector,
};
use rusqlite::{Row, params};

use super::changes::{changes_library, replay};
use super::{SqliteLibrary, unkept};

const COMPUTER: &str = "computer";
const PHONE: &str = "phone";

impl EventLog for SqliteLibrary {
    fn known(&self) -> Result<VersionVector, LibraryError> {
        let database = self.database();
        let mut statement = database
            .prepare("SELECT device, max(seq) FROM events GROUP BY device")
            .map_err(unkept)?;
        statement
            .query_map([], |row| {
                Ok((DeviceId::new(row.get::<_, String>(0)?), number(row, 1)?))
            })
            .and_then(Iterator::collect)
            .map_err(unkept)
    }

    fn events_beyond(&self, known: &VersionVector) -> Result<Vec<Event>, LibraryError> {
        let held = self.known()?;
        let database = self.database();
        let mut statement = database
            .prepare(
                "SELECT seq, stamp, kind, payload FROM events
                WHERE device = ?1 AND seq > ?2 ORDER BY seq",
            )
            .map_err(unkept)?;
        let mut beyond = Vec::new();
        for (device, _) in held.entries() {
            let after = known
                .entries()
                .find_map(|(known, seq)| (known == device).then_some(seq))
                .unwrap_or_default();
            let events = statement
                .query_map(params![device.to_string(), signed(after)], |row| {
                    Ok(Event {
                        device: device.clone(),
                        seq: number(row, 0)?,
                        stamp: number(row, 1)?,
                        kind: row.get(2)?,
                        payload: row.get(3)?,
                    })
                })
                .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
                .map_err(unkept)?;
            beyond.extend(events);
        }
        Ok(beyond)
    }

    fn merge(&mut self, events: &[Event]) -> Result<Merged, LibraryError> {
        let mut database = self.database();
        let transaction = database.transaction().map_err(unkept)?;
        let mut merged = Merged::default();
        for event in events {
            let added = transaction
                .execute(
                    "INSERT OR IGNORE INTO events (device, seq, at, stamp, kind, payload)
                    VALUES (?1, ?2, ?3 / 1000, ?3, ?4, ?5)",
                    params![
                        event.device.to_string(),
                        signed(event.seq),
                        signed(event.stamp),
                        event.kind,
                        event.payload
                    ],
                )
                .map_err(unkept)?;
            merged.added += added;
            merged.library_changed |= added > 0 && changes_library(&event.kind, &event.payload);
        }
        if merged.library_changed {
            replay(&transaction).map_err(unkept)?;
        }
        transaction.commit().map_err(unkept)?;
        Ok(merged)
    }
}

impl DeviceRegistry for SqliteLibrary {
    fn own_device(&self) -> Result<DeviceId, LibraryError> {
        self.database()
            .query_row("SELECT id FROM device", [], |row| row.get::<_, String>(0))
            .map(DeviceId::new)
            .map_err(unkept)
    }

    fn paired_devices(&self) -> Result<Vec<PairedDevice>, LibraryError> {
        let database = self.database();
        let mut statement = database
            .prepare("SELECT id, kind, key, synced FROM peers ORDER BY rowid")
            .map_err(unkept)?;
        statement
            .query_map([], |row| {
                Ok(PairedDevice {
                    id: DeviceId::new(row.get::<_, String>(0)?),
                    kind: if row.get::<_, String>(1)? == PHONE {
                        DeviceKind::Phone
                    } else {
                        DeviceKind::Computer
                    },
                    key: SyncKey(row.get(2)?),
                    synced: row
                        .get::<_, Option<i64>>(3)?
                        .and_then(|at| u64::try_from(at).ok()),
                })
            })
            .and_then(Iterator::collect)
            .map_err(unkept)
    }

    fn pair_device(&mut self, device: &PairedDevice) -> Result<(), LibraryError> {
        let kind = match device.kind {
            DeviceKind::Computer => COMPUTER,
            DeviceKind::Phone => PHONE,
        };
        self.database()
            .execute(
                "INSERT OR REPLACE INTO peers VALUES (?1, ?2, ?3, NULL)",
                params![device.id.to_string(), kind, device.key.0],
            )
            .map_err(unkept)?;
        Ok(())
    }

    fn forget_device(&mut self, device: &DeviceId) -> Result<(), LibraryError> {
        self.database()
            .execute("DELETE FROM peers WHERE id = ?1", [device.to_string()])
            .map_err(unkept)?;
        Ok(())
    }

    fn mark_synced(&mut self, device: &DeviceId) -> Result<(), LibraryError> {
        self.database()
            .execute(
                "UPDATE peers SET synced = unixepoch() WHERE id = ?1",
                [device.to_string()],
            )
            .map_err(unkept)?;
        Ok(())
    }
}

/// `SQLite` has no unsigned integers, and these numbers are never negative.
fn signed(number: u64) -> i64 {
    i64::try_from(number).unwrap_or(i64::MAX)
}

fn number(row: &Row, column: usize) -> rusqlite::Result<u64> {
    Ok(u64::try_from(row.get::<_, i64>(column)?).unwrap_or_default())
}
