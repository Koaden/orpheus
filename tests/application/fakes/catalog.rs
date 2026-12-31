use orpheus_domain::{
    Album, AlbumId, AlbumPage, Artist, ArtistId, ArtistPage, CatalogError, Discography,
    SearchResults, Track, TrackCatalog,
};

#[derive(Clone, Default)]
pub struct FixedCatalog {
    pub found: Vec<Track>,
    pub found_artists: Vec<Artist>,
    pub found_albums: Vec<Album>,
    pub radio: Vec<Track>,
    pub artist: Option<ArtistPage>,
    pub album: Option<AlbumPage>,
}

impl TrackCatalog for FixedCatalog {
    fn search(&self, _query: &str) -> Result<SearchResults, CatalogError> {
        Ok(SearchResults {
            tracks: self.found.clone(),
            artists: self.found_artists.clone(),
            albums: self.found_albums.clone(),
        })
    }

    fn radio(&self, _seed: &Track) -> Result<Vec<Track>, CatalogError> {
        Ok(self.radio.clone())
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
