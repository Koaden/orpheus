use orpheus_domain::{
    LibraryError, MixLink, MixSubject, Playlist, PlaylistArt, PlaylistId, PlaylistLibrary,
    PlaylistName, PlaylistPicture, Track, TrackId,
};
use rusqlite::{Transaction, params};
use serde_json::json;

use super::{SqliteLibrary, StoredTrack, readable, unkept};

/// The liked songs have no row of their own, being always there.
const LIST: &str = "
    WITH listed (id, name, rank) AS (
        SELECT ?1, NULL, 0
        UNION ALL SELECT id, name, rowid FROM playlists
    )
    SELECT id, name,
        (SELECT count(*) FROM playlist_tracks WHERE playlist = listed.id),
        (SELECT picture FROM playlist_pictures WHERE playlist = listed.id),
        EXISTS (SELECT 1 FROM playlist_shuffles WHERE playlist = listed.id),
        mix.subject, mix.cover
    FROM listed LEFT JOIN playlist_mixes AS mix ON mix.playlist = listed.id
    ORDER BY rank
";

const COVERS: &str = "
    SELECT payload ->> 'cover' FROM playlist_tracks
    WHERE playlist = ?1 AND payload ->> 'cover' IS NOT NULL ORDER BY rowid
";

/// Appends an event and applies it to the state tables, or neither.
const APPEND: &str = "
    INSERT INTO events (device, seq, at, kind, payload)
    SELECT id,
        1 + (SELECT coalesce(max(seq), 0) FROM events WHERE events.device = device.id),
        unixepoch(), ?1, ?2
    FROM device
";

impl SqliteLibrary {
    pub(super) fn change(
        &mut self,
        kind: &str,
        payload: &serde_json::Value,
        apply: impl FnOnce(&Transaction) -> rusqlite::Result<usize>,
    ) -> Result<(), LibraryError> {
        let mut database = self.database();
        let transaction = database.transaction().map_err(unkept)?;
        // A change of nothing is not an event.
        if apply(&transaction).map_err(unkept)? > 0 {
            transaction
                .execute(APPEND, [kind, &payload.to_string()])
                .map_err(unkept)?;
        }
        transaction.commit().map_err(unkept)
    }
}

impl PlaylistLibrary for SqliteLibrary {
    fn playlists(&self) -> Result<Vec<Playlist>, LibraryError> {
        let database = self.database();
        let mut statement = database.prepare(LIST).map_err(unkept)?;
        let mut covers = database.prepare(COVERS).map_err(unkept)?;
        let rows = statement
            .query_map([PlaylistId::liked().to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, u32>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, bool>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                ))
            })
            .map_err(unkept)?;
        rows.map(|row| {
            let (id, name, size, picture, shuffled, subject, cover) = row.map_err(unkept)?;
            let mix = subject.map(|key: String| MixLink {
                subject: MixSubject::from_key(&key),
                cover,
            });
            let picture =
                picture.and_then(|url| readable("playlist picture", PlaylistPicture::new(url)));
            let covers = covers
                .query_map([&id], |row| row.get::<_, String>(0))
                .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
                .map_err(unkept)?;
            let name = name.and_then(|name| readable("playlist name", PlaylistName::new(&name)));
            Ok(Playlist {
                id: playlist_id(id)?,
                name,
                size: size as usize,
                art: PlaylistArt::of_playlist(picture, mix.as_ref(), covers),
                mix,
                shuffled,
            })
        })
        .collect()
    }

    fn playlist_tracks(&self, playlist: &PlaylistId) -> Result<Vec<Track>, LibraryError> {
        let database = self.database();
        let mut statement = database
            .prepare("SELECT payload FROM playlist_tracks WHERE playlist = ?1 ORDER BY rowid")
            .map_err(unkept)?;
        let payloads = statement
            .query_map([playlist.to_string()], |row| row.get::<_, String>(0))
            .map_err(unkept)?;
        payloads
            .map(|payload| {
                let stored: StoredTrack =
                    serde_json::from_str(&payload.map_err(unkept)?).map_err(unkept)?;
                Ok(stored.into())
            })
            .collect()
    }

    fn create_playlist(&mut self, name: &PlaylistName) -> Result<PlaylistId, LibraryError> {
        let id: String = self
            .database()
            .query_row("SELECT lower(hex(randomblob(16)))", [], |row| row.get(0))
            .map_err(unkept)?;
        let payload = json!({"playlist": id, "name": name.as_str()});
        self.change("playlist_created", &payload, |transaction| {
            transaction.execute(
                "INSERT INTO playlists VALUES (?1, ?2)",
                [&id, name.as_str()],
            )
        })?;
        playlist_id(id)
    }

    fn delete_playlist(&mut self, playlist: &PlaylistId) -> Result<(), LibraryError> {
        let id = playlist.to_string();
        let payload = json!({"playlist": id});
        self.change("playlist_deleted", &payload, |transaction| {
            transaction.execute("DELETE FROM playlist_tracks WHERE playlist = ?1", [&id])?;
            transaction.execute("DELETE FROM playlist_pictures WHERE playlist = ?1", [&id])?;
            transaction.execute("DELETE FROM playlist_shuffles WHERE playlist = ?1", [&id])?;
            transaction.execute("DELETE FROM playlist_mixes WHERE playlist = ?1", [&id])?;
            transaction.execute("DELETE FROM playlists WHERE id = ?1", [&id])
        })
    }

    fn rename_playlist(
        &mut self,
        playlist: &PlaylistId,
        name: &PlaylistName,
    ) -> Result<(), LibraryError> {
        let id = playlist.to_string();
        let payload = json!({"playlist": id, "name": name.as_str()});
        self.change("playlist_renamed", &payload, |transaction| {
            transaction.execute(
                "UPDATE playlists SET name = ?2 WHERE id = ?1 AND name <> ?2",
                [&id, name.as_str()],
            )
        })
    }

    fn set_playlist_shuffle(
        &mut self,
        playlist: &PlaylistId,
        shuffled: bool,
    ) -> Result<(), LibraryError> {
        let id = playlist.to_string();
        let payload = json!({"playlist": id, "shuffled": shuffled});
        let statement = if shuffled {
            "INSERT OR IGNORE INTO playlist_shuffles
                SELECT ?1 WHERE ?1 = ?2 OR EXISTS (SELECT 1 FROM playlists WHERE id = ?1)"
        } else {
            "DELETE FROM playlist_shuffles WHERE playlist = ?1"
        };
        let liked = PlaylistId::liked().to_string();
        self.change("playlist_shuffle_set", &payload, |transaction| {
            if shuffled {
                transaction.execute(statement, [&id, &liked])
            } else {
                transaction.execute(statement, [&id])
            }
        })
    }

    fn move_in_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
        to: usize,
    ) -> Result<(), LibraryError> {
        let (id, track) = (playlist.to_string(), track.to_string());
        let payload = json!({"playlist": id, "track": track, "to": to});
        self.change("track_moved", &payload, |transaction| {
            reorder(transaction, &id, &track, to)
        })
    }

    fn set_playlist_picture(
        &mut self,
        playlist: &PlaylistId,
        picture: Option<&PlaylistPicture>,
    ) -> Result<(), LibraryError> {
        let id = playlist.to_string();
        if let Some(picture) = picture.map(PlaylistPicture::as_str) {
            let payload = json!({"playlist": id, "picture": picture});
            self.change("playlist_picture_set", &payload, |transaction| {
                transaction.execute(
                    "INSERT OR REPLACE INTO playlist_pictures
                        SELECT ?1, ?2 WHERE EXISTS (SELECT 1 FROM playlists WHERE id = ?1)",
                    [&id, picture],
                )
            })
        } else {
            let payload = json!({"playlist": id});
            self.change("playlist_picture_removed", &payload, |transaction| {
                transaction.execute("DELETE FROM playlist_pictures WHERE playlist = ?1", [&id])
            })
        }
    }

    fn set_playlist_mix(
        &mut self,
        playlist: &PlaylistId,
        mix: &MixLink,
    ) -> Result<(), LibraryError> {
        let id = playlist.to_string();
        let payload = json!({"playlist": id, "subject": mix.subject.key(), "cover": mix.cover});
        self.change("playlist_mix_set", &payload, |transaction| {
            transaction.execute(
                "INSERT OR REPLACE INTO playlist_mixes
                    SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM playlists WHERE id = ?1)",
                params![id, mix.subject.key(), mix.cover],
            )
        })
    }

    fn add_to_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &Track,
    ) -> Result<(), LibraryError> {
        let id = playlist.to_string();
        let stored = StoredTrack::from(track);
        let kept = serde_json::to_string(&stored).map_err(unkept)?;
        let payload = json!({"playlist": id, "track": stored});
        self.change("track_added", &payload, |transaction| {
            transaction.execute(
                "INSERT OR IGNORE INTO playlist_tracks
                    SELECT ?1, ?2, ?3
                    WHERE ?1 = ?4 OR EXISTS (SELECT 1 FROM playlists WHERE id = ?1)",
                params![
                    id,
                    track.id().to_string(),
                    kept,
                    PlaylistId::liked().to_string()
                ],
            )
        })
    }

    fn remove_from_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
    ) -> Result<(), LibraryError> {
        let (id, track) = (playlist.to_string(), track.to_string());
        let payload = json!({"playlist": id, "track": track});
        self.change("track_removed", &payload, |transaction| {
            transaction.execute(
                "DELETE FROM playlist_tracks WHERE playlist = ?1 AND track = ?2",
                [&id, &track],
            )
        })
    }
}

fn playlist_id(id: String) -> Result<PlaylistId, LibraryError> {
    PlaylistId::new(id).ok_or_else(|| unkept("a playlist has a blank identifier"))
}

/// The tracks are kept in the order of their rows, which are written again.
fn reorder(
    transaction: &Transaction,
    playlist: &str,
    track: &str,
    to: usize,
) -> rusqlite::Result<usize> {
    let mut statement = transaction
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
    transaction.execute(
        "DELETE FROM playlist_tracks WHERE playlist = ?1",
        [playlist],
    )?;
    let mut insert = transaction.prepare("INSERT INTO playlist_tracks VALUES (?1, ?2, ?3)")?;
    for (track, payload) in &rows {
        insert.execute([playlist, track.as_str(), payload.as_str()])?;
    }
    Ok(rows.len())
}
