use std::thread::{self, JoinHandle};

use orpheus_domain::{CatalogError, Track, TrackCatalog};

/// Loads a radio in the background, one at a time.
pub(super) struct RadioLoader<C> {
    catalog: C,
    pending: Option<JoinHandle<Result<Vec<Track>, CatalogError>>>,
}

impl<C: TrackCatalog + Clone + Send + 'static> RadioLoader<C> {
    pub(super) fn new(catalog: C) -> Self {
        Self {
            catalog,
            pending: None,
        }
    }

    pub(super) fn request(&mut self, seed: &Track) {
        if self.pending.is_none() {
            let catalog = self.catalog.clone();
            let seed = seed.clone();
            self.pending = Some(thread::spawn(move || catalog.radio(&seed)));
        }
    }

    pub(super) fn is_ready(&self) -> bool {
        self.pending.as_ref().is_some_and(JoinHandle::is_finished)
    }

    /// The requested tracks, waiting for them if needed. None without a request.
    pub(super) fn receive(&mut self) -> Result<Vec<Track>, CatalogError> {
        let Some(pending) = self.pending.take() else {
            return Ok(Vec::new());
        };
        pending
            .join()
            .map_err(|_| CatalogError::Unavailable("the radio could not be loaded".into()))?
    }

    pub(super) fn cancel(&mut self) {
        self.pending = None;
    }
}
