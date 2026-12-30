use orpheus_domain::{Album, AlbumId, Artist, ArtistId, CollectionLibrary, LibraryError};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{SqliteLibrary, unkept};

const ARTIST: &str = "artist";
const ALBUM: &str = "album";

#[derive(Serialize, Deserialize)]
pub(super) struct StoredArtist {
    id: String,
    name: String,
    cover: Option<String>,
}

impl From<&Artist> for StoredArtist {
    fn from(artist: &Artist) -> Self {
        Self {
            id: artist.id.to_string(),
            name: artist.name.clone(),
            cover: artist.cover.clone(),
        }
    }
}

impl StoredArtist {
    pub(super) fn into_artist(self) -> Option<Artist> {
        Some(Artist {
            id: ArtistId::new(self.id)?,
            name: self.name,
            cover: self.cover,
        })
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct StoredAlbum {
    id: String,
    title: String,
    artist: String,
    kind: String,
    year: Option<String>,
    cover: Option<String>,
}

impl From<&Album> for StoredAlbum {
    fn from(album: &Album) -> Self {
        Self {
            id: album.id.to_string(),
            title: album.title.clone(),
            artist: album.artist.clone(),
            kind: album.kind.clone(),
            year: album.year.clone(),
            cover: album.cover.clone(),
        }
    }
}

impl StoredAlbum {
    pub(super) fn into_album(self) -> Option<Album> {
        Some(Album {
            id: AlbumId::new(self.id)?,
            title: self.title,
            artist: self.artist,
            kind: self.kind,
            year: self.year,
            cover: self.cover,
        })
    }
}

impl SqliteLibrary {
    fn kept<T: DeserializeOwned>(&self, kind: &str) -> Result<Vec<T>, LibraryError> {
        let database = self.database();
        let mut statement = database
            .prepare("SELECT payload FROM collection WHERE kind = ?1 ORDER BY rowid DESC")
            .map_err(unkept)?;
        let payloads = statement
            .query_map([kind], |row| row.get::<_, String>(0))
            .map_err(unkept)?;
        payloads
            .map(|payload| serde_json::from_str(&payload.map_err(unkept)?).map_err(unkept))
            .collect()
    }

    fn keep(
        &mut self,
        kind: &str,
        id: &str,
        stored: &impl Serialize,
        event: &str,
    ) -> Result<(), LibraryError> {
        let payload = serde_json::to_value(stored).map_err(unkept)?;
        let kept = payload.to_string();
        self.change(event, &payload, |transaction| {
            transaction.execute(
                "INSERT OR IGNORE INTO collection VALUES (?1, ?2, ?3)",
                [kind, id, &kept],
            )
        })
    }

    fn drop_kept(&mut self, kind: &str, id: &str, event: &str) -> Result<(), LibraryError> {
        self.change(event, &json!({ "id": id }), |transaction| {
            transaction.execute(
                "DELETE FROM collection WHERE kind = ?1 AND id = ?2",
                [kind, id],
            )
        })
    }
}

impl CollectionLibrary for SqliteLibrary {
    fn followed_artists(&self) -> Result<Vec<Artist>, LibraryError> {
        let artists = self.kept::<StoredArtist>(ARTIST)?;
        Ok(artists
            .into_iter()
            .filter_map(StoredArtist::into_artist)
            .collect())
    }

    fn follow_artist(&mut self, artist: &Artist) -> Result<(), LibraryError> {
        let stored = StoredArtist::from(artist);
        self.keep(ARTIST, &stored.id, &stored, "artist_followed")
    }

    fn unfollow_artist(&mut self, artist: &ArtistId) -> Result<(), LibraryError> {
        self.drop_kept(ARTIST, &artist.to_string(), "artist_unfollowed")
    }

    fn saved_albums(&self) -> Result<Vec<Album>, LibraryError> {
        let albums = self.kept::<StoredAlbum>(ALBUM)?;
        Ok(albums
            .into_iter()
            .filter_map(StoredAlbum::into_album)
            .collect())
    }

    fn save_album(&mut self, album: &Album) -> Result<(), LibraryError> {
        let stored = StoredAlbum::from(album);
        self.keep(ALBUM, &stored.id, &stored, "album_saved")
    }

    fn remove_album(&mut self, album: &AlbumId) -> Result<(), LibraryError> {
        self.drop_kept(ALBUM, &album.to_string(), "album_removed")
    }
}
