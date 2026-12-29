use orpheus_domain::{
    Album, AlbumId, AlbumPage, Artist, ArtistId, ArtistPage, CatalogError, Discography, Track,
    TrackCatalog,
};

use crate::search_tracks::SearchTracks;

/// What a listener looks through in the catalog: the last search and the last pages.
pub struct Browsing<C> {
    search_tracks: SearchTracks<C>,
    discography: C,
    /// The last search, which results are picked from by position.
    results: Vec<Track>,
    /// What the results answer.
    query: String,
    found_artists: Vec<Artist>,
    found_albums: Vec<Album>,
    /// The pages last opened, kept so that playing from one does not load it again.
    artist_page: Option<ArtistPage>,
    album_page: Option<AlbumPage>,
}

impl<C: TrackCatalog + Discography + Clone> Browsing<C> {
    pub(crate) fn new(catalog: C) -> Self {
        Self {
            search_tracks: SearchTracks::new(catalog.clone()),
            discography: catalog,
            results: Vec::new(),
            query: String::new(),
            found_artists: Vec::new(),
            found_albums: Vec::new(),
            artist_page: None,
            album_page: None,
        }
    }

    pub fn results(&self) -> &[Track] {
        &self.results
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn found_artists(&self) -> &[Artist] {
        &self.found_artists
    }

    pub fn found_albums(&self) -> &[Album] {
        &self.found_albums
    }

    pub(crate) fn search(&mut self, query: &str) -> Result<&[Track], CatalogError> {
        let found = self.search_tracks.run(query)?;
        self.results = found.tracks;
        self.found_artists = found.artists;
        self.found_albums = found.albums;
        query.clone_into(&mut self.query);
        Ok(&self.results)
    }

    pub(crate) fn artist(&mut self, id: &ArtistId) -> Result<&ArtistPage, CatalogError> {
        let page = match self.artist_page.take() {
            Some(page) if page.artist.id == *id => page,
            _ => self.discography.artist(id)?,
        };
        Ok(self.artist_page.insert(page))
    }

    pub(crate) fn album(&mut self, id: &AlbumId) -> Result<&AlbumPage, CatalogError> {
        let page = match self.album_page.take() {
            Some(page) if page.album.id == *id => page,
            _ => self.discography.album(id)?,
        };
        Ok(self.album_page.insert(page))
    }

    /// The tracks of the pages and of the results.
    pub(crate) fn shown(&self) -> impl Iterator<Item = &Track> {
        let artist_tracks = self.artist_page.iter().flat_map(|page| &page.tracks);
        let album_tracks = self.album_page.iter().flat_map(|page| &page.tracks);
        artist_tracks.chain(album_tracks).chain(&self.results)
    }
}
