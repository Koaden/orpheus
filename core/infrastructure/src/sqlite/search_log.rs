use orpheus_domain::{LibraryError, SearchLog, SearchPick, Track};
use serde::{Deserialize, Serialize};

use super::collection::{StoredAlbum, StoredArtist};
use super::{SqliteLibrary, StoredTrack, readable, unkept};

const PICKED: &str = "
    SELECT payload, max(rowid) AS last FROM events
    WHERE kind = 'picked'
    GROUP BY coalesce(
        'track ' || (payload ->> '$.track.video_id'),
        'artist ' || (payload ->> '$.artist.id'),
        'album ' || (payload ->> '$.album.id')
    )
    ORDER BY last DESC
";

/// The payload of a `picked` event.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum StoredPick {
    Track(StoredTrack),
    Artist(StoredArtist),
    Album(StoredAlbum),
}

impl From<&SearchPick> for StoredPick {
    fn from(pick: &SearchPick) -> Self {
        match pick {
            SearchPick::Track(track) => Self::Track(track.into()),
            SearchPick::Artist(artist) => Self::Artist(artist.into()),
            SearchPick::Album(album) => Self::Album(album.into()),
        }
    }
}

impl StoredPick {
    fn into_pick(self) -> Option<SearchPick> {
        match self {
            Self::Track(track) => Some(SearchPick::Track(Track::from(track))),
            Self::Artist(artist) => artist.into_artist().map(SearchPick::Artist),
            Self::Album(album) => album.into_album().map(SearchPick::Album),
        }
    }
}

impl SearchLog for SqliteLibrary {
    fn log_picked(&mut self, pick: &SearchPick) -> Result<(), LibraryError> {
        let payload = serde_json::to_value(StoredPick::from(pick)).map_err(unkept)?;
        // The event is all there is to keep.
        self.change("picked", &payload, |_| Ok(1))
    }

    fn picked(&self) -> Result<Vec<SearchPick>, LibraryError> {
        let database = self.database();
        let mut statement = database.prepare(PICKED).map_err(unkept)?;
        let payloads = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(unkept)?;
        payloads
            .filter_map(|payload| {
                let payload = match payload {
                    Ok(payload) => payload,
                    Err(error) => return Some(Err(unkept(error))),
                };
                readable("search pick", serde_json::from_str::<StoredPick>(&payload))
                    .and_then(StoredPick::into_pick)
                    .map(Ok)
            })
            .collect()
    }
}
