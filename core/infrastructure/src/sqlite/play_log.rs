use orpheus_domain::{LibraryError, PlayLog, Played, PlaylistId};
use serde::{Deserialize, Serialize};

use super::collection::StoredAlbum;
use super::{SqliteLibrary, readable, unkept};

const PLAYED: &str = "
    SELECT payload, max(rowid) AS last FROM events
    WHERE kind = 'played'
    GROUP BY coalesce(payload ->> 'playlist', payload ->> '$.album.id')
    ORDER BY last DESC
";

/// The payload of a `played` event.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum StoredPlayed {
    Playlist(String),
    Album(StoredAlbum),
}

impl From<&Played> for StoredPlayed {
    fn from(played: &Played) -> Self {
        match played {
            Played::Playlist(id) => Self::Playlist(id.to_string()),
            Played::Album(album) => Self::Album(album.into()),
        }
    }
}

impl StoredPlayed {
    fn into_played(self) -> Option<Played> {
        match self {
            Self::Playlist(id) => PlaylistId::new(id).map(Played::Playlist),
            Self::Album(album) => album.into_album().map(Played::Album),
        }
    }
}

impl PlayLog for SqliteLibrary {
    fn log_played(&mut self, played: &Played) -> Result<(), LibraryError> {
        let payload = serde_json::to_value(StoredPlayed::from(played)).map_err(unkept)?;
        // The event is all there is to keep.
        self.change("played", &payload, |_| Ok(1))
    }

    fn played(&self) -> Result<Vec<Played>, LibraryError> {
        let database = self.database();
        let mut statement = database.prepare(PLAYED).map_err(unkept)?;
        let payloads = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(unkept)?;
        payloads
            .filter_map(|payload| {
                let payload = match payload {
                    Ok(payload) => payload,
                    Err(error) => return Some(Err(unkept(error))),
                };
                readable("play", serde_json::from_str::<StoredPlayed>(&payload))
                    .and_then(StoredPlayed::into_played)
                    .map(Ok)
            })
            .collect()
    }
}
