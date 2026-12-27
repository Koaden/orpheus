use orpheus_domain::{CatalogError, Track, TrackCatalog};

pub struct SearchTracks<C> {
    catalog: C,
}

impl<C: TrackCatalog> SearchTracks<C> {
    pub fn new(catalog: C) -> Self {
        Self { catalog }
    }

    pub fn run(&self, query: &str) -> Result<Vec<Track>, CatalogError> {
        self.catalog.search(query)
    }
}
