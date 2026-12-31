use std::sync::{Arc, Mutex};

use orpheus_domain::{
    Album, AlbumId, AlbumPage, Artist, ArtistId, ArtistPage, CatalogError, Discography, GenreGuide,
    GenrePlaylist, SearchResults, Source, Track, TrackCatalog,
};

#[derive(Clone, Default)]
pub struct FixedCatalog {
    pub found: Vec<Track>,
    pub found_artists: Vec<Artist>,
    pub found_albums: Vec<Album>,
    pub radio: Vec<Track>,
    /// The radio of one seed, by video id, instead of the one above.
    pub radios: Vec<(&'static str, Vec<Track>)>,
    /// The seeds whose radio cannot be had.
    pub failing: Vec<&'static str>,
    pub album_radio: Vec<Track>,
    /// What radios were asked from: video ids, and albums after `album:`.
    pub asked: Arc<Mutex<Vec<String>>>,
    pub artist: Option<ArtistPage>,
    pub album: Option<AlbumPage>,
    pub genres: Vec<GenrePlaylist>,
    pub genres_down: bool,
    pub genre_tracks: Vec<Track>,
}

impl FixedCatalog {
    fn note(&self, asked: String) {
        self.asked.lock().expect("no test panics here").push(asked);
    }
}

impl TrackCatalog for FixedCatalog {
    fn search(&self, _query: &str) -> Result<SearchResults, CatalogError> {
        Ok(SearchResults {
            tracks: self.found.clone(),
            artists: self.found_artists.clone(),
            albums: self.found_albums.clone(),
        })
    }

    fn radio(&self, seed: &Track) -> Result<Vec<Track>, CatalogError> {
        let Source::YouTube { video_id } = seed.source();
        self.note(video_id.clone());
        if self.failing.contains(&video_id.as_str()) {
            return Err(CatalogError::Unavailable("no radio".into()));
        }
        let own = self.radios.iter().find(|(seed, _)| seed == video_id);
        Ok(own.map_or_else(|| self.radio.clone(), |(_, radio)| radio.clone()))
    }

    fn album_radio(&self, album: &AlbumId) -> Result<Vec<Track>, CatalogError> {
        self.note(format!("album:{album}"));
        Ok(self.album_radio.clone())
    }
}

impl GenreGuide for FixedCatalog {
    fn genre_playlists(&self, _artists: &[String]) -> Result<Vec<GenrePlaylist>, CatalogError> {
        if self.genres_down {
            return Err(CatalogError::Unavailable("no genres".into()));
        }
        Ok(self.genres.clone())
    }

    fn genre_tracks(&self, playlist: &str) -> Result<Vec<Track>, CatalogError> {
        self.note(format!("genre:{playlist}"));
        Ok(self.genre_tracks.clone())
    }
}

impl Discography for FixedCatalog {
    fn artist(&self, _id: &ArtistId) -> Result<ArtistPage, CatalogError> {
        let page = self.artist.clone();
        page.ok_or_else(|| CatalogError::Unavailable("no such artist".into()))
    }

    fn has_artist_page(&self, _id: &ArtistId) -> Result<bool, CatalogError> {
        Ok(self.artist.is_some())
    }

    fn album(&self, _id: &AlbumId) -> Result<AlbumPage, CatalogError> {
        let page = self.album.clone();
        page.ok_or_else(|| CatalogError::Unavailable("no such album".into()))
    }
}
