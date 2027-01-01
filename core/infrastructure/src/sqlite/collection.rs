use orpheus_domain::{Album, AlbumId, Artist, ArtistId, CollectionLibrary, LibraryError};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::changes::Change;
use super::{SqliteLibrary, unkept};

pub(super) const ARTIST: &str = "artist";
pub(super) const ALBUM: &str = "album";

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
    pub(super) fn id(&self) -> &str {
        &self.id
    }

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
    pub(super) fn id(&self) -> &str {
        &self.id
    }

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
        self.change(&Change::ArtistFollowed(artist.into()))
    }

    fn unfollow_artist(&mut self, artist: &ArtistId) -> Result<(), LibraryError> {
        self.change(&Change::ArtistUnfollowed {
            id: artist.to_string(),
        })
    }

    fn saved_albums(&self) -> Result<Vec<Album>, LibraryError> {
        let albums = self.kept::<StoredAlbum>(ALBUM)?;
        Ok(albums
            .into_iter()
            .filter_map(StoredAlbum::into_album)
            .collect())
    }

    fn save_album(&mut self, album: &Album) -> Result<(), LibraryError> {
        self.change(&Change::AlbumSaved(album.into()))
    }

    fn remove_album(&mut self, album: &AlbumId) -> Result<(), LibraryError> {
        self.change(&Change::AlbumRemoved {
            id: album.to_string(),
        })
    }
}
