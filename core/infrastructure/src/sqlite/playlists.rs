use orpheus_domain::{
    LibraryError, MixLink, MixSubject, Playlist, PlaylistArt, PlaylistId, PlaylistLibrary,
    PlaylistName, PlaylistPicture, Track, TrackId,
};

use super::changes::Change;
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
        self.change(&Change::PlaylistCreated {
            playlist: id.clone(),
            name: name.as_str().into(),
        })?;
        playlist_id(id)
    }

    fn delete_playlist(&mut self, playlist: &PlaylistId) -> Result<(), LibraryError> {
        self.change(&Change::PlaylistDeleted {
            playlist: playlist.to_string(),
        })
    }

    fn rename_playlist(
        &mut self,
        playlist: &PlaylistId,
        name: &PlaylistName,
    ) -> Result<(), LibraryError> {
        self.change(&Change::PlaylistRenamed {
            playlist: playlist.to_string(),
            name: name.as_str().into(),
        })
    }

    fn set_playlist_shuffle(
        &mut self,
        playlist: &PlaylistId,
        shuffled: bool,
    ) -> Result<(), LibraryError> {
        self.change(&Change::PlaylistShuffleSet {
            playlist: playlist.to_string(),
            shuffled,
        })
    }

    fn move_in_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
        to: usize,
    ) -> Result<(), LibraryError> {
        self.change(&Change::TrackMoved {
            playlist: playlist.to_string(),
            track: track.to_string(),
            to,
        })
    }

    fn set_playlist_picture(
        &mut self,
        playlist: &PlaylistId,
        picture: Option<&PlaylistPicture>,
    ) -> Result<(), LibraryError> {
        let playlist = playlist.to_string();
        self.change(&match picture {
            Some(picture) => Change::PlaylistPictureSet {
                playlist,
                picture: picture.as_str().into(),
            },
            None => Change::PlaylistPictureRemoved { playlist },
        })
    }

    fn set_playlist_mix(
        &mut self,
        playlist: &PlaylistId,
        mix: &MixLink,
    ) -> Result<(), LibraryError> {
        self.change(&Change::PlaylistMixSet {
            playlist: playlist.to_string(),
            subject: mix.subject.key(),
            cover: mix.cover.clone(),
        })
    }

    fn add_to_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &Track,
    ) -> Result<(), LibraryError> {
        self.change(&Change::TrackAdded {
            playlist: playlist.to_string(),
            track: track.into(),
        })
    }

    fn remove_from_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
    ) -> Result<(), LibraryError> {
        self.change(&Change::TrackRemoved {
            playlist: playlist.to_string(),
            track: track.to_string(),
        })
    }
}

fn playlist_id(id: String) -> Result<PlaylistId, LibraryError> {
    PlaylistId::new(id).ok_or_else(|| unkept("a playlist has a blank identifier"))
}
