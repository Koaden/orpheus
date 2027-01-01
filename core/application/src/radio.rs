//! Finds what goes on after the queue, from the catalog or from the device.

use std::collections::HashSet;
use std::thread::{self, JoinHandle};

use orpheus_domain::{
    CatalogError, DownloadLibrary, ListeningHistory, PlaylistId, PlaylistLibrary, Queue,
    Randomness, Seeds, Taste, Track, TrackCatalog, TrackId, blend, pick_downloaded,
};

/// How many of the last listens tell the listener's taste.
pub(crate) const TASTE_WINDOW: usize = 1000;

type Mixes = Result<Vec<Vec<Track>>, CatalogError>;

/// Where the radio asked for comes from.
enum Pending {
    /// Online: asked from the catalog, in the background.
    Catalog(JoinHandle<Mixes>),
    /// Offline: the downloads, which are picked from when received.
    Device,
}

/// Loads a radio, one at a time.
pub(crate) struct Radio<C, L> {
    catalog: C,
    /// Not `Send`: only read from the caller's thread.
    library: L,
    pending: Option<Pending>,
}

impl<C, L> Radio<C, L>
where
    C: TrackCatalog + Clone + Send + 'static,
    L: ListeningHistory + PlaylistLibrary + DownloadLibrary,
{
    pub(crate) fn new(catalog: C, library: L) -> Self {
        Self {
            catalog,
            library,
            pending: None,
        }
    }

    pub(crate) fn request(
        &mut self,
        queue: &Queue,
        offline: bool,
        randomness: &mut impl Randomness,
    ) {
        if self.pending.is_some() {
            return;
        }
        if offline {
            self.pending = Some(Pending::Device);
            return;
        }
        let catalog = self.catalog.clone();
        let seeds = Seeds::of(queue, randomness);
        let queued = queued(queue);
        let mixes = thread::spawn(move || mixes(&catalog, &seeds, &queued));
        self.pending = Some(Pending::Catalog(mixes));
    }

    pub(crate) fn is_ready(&self) -> bool {
        match &self.pending {
            Some(Pending::Catalog(mixes)) => mixes.is_finished(),
            Some(Pending::Device) => true,
            None => false,
        }
    }

    /// The requested tracks to add to the queue, waiting for them if needed. None
    /// without a request.
    pub(crate) fn receive(
        &mut self,
        queue: &Queue,
        randomness: &mut impl Randomness,
    ) -> Result<Vec<Track>, CatalogError> {
        let Some(pending) = self.pending.take() else {
            return Ok(Vec::new());
        };
        let taste = self.taste();
        let mut left_out = queued(queue);
        left_out.extend(taste.rejected().iter().cloned());
        left_out.extend(queue.removed().iter().cloned());
        match pending {
            Pending::Catalog(mixes) => {
                let mixes = mixes
                    .join()
                    .map_err(|_| unavailable("the radio failed"))??;
                let mut tracks = blend(mixes, &left_out);
                taste.prefer(&mut tracks);
                Ok(tracks)
            }
            Pending::Device => {
                let downloads = self.library.downloads();
                let downloads = downloads.map_err(unavailable)?;
                Ok(pick_downloaded(downloads, queue, &left_out, randomness))
            }
        }
    }

    pub(crate) fn cancel(&mut self) {
        self.pending = None;
    }

    /// A library that cannot be read is no reason to stop the music.
    fn taste(&self) -> Taste {
        let liked = self.library.playlist_tracks(&PlaylistId::liked());
        let liked = liked.unwrap_or_else(|error| {
            log::warn!("likes not read: {error}");
            Vec::new()
        });
        let listens = self.library.listens(TASTE_WINDOW);
        let listens = listens.unwrap_or_else(|error| {
            log::warn!("listens not read: {error}");
            Vec::new()
        });
        Taste::new(&liked, &listens)
    }
}

fn queued(queue: &Queue) -> HashSet<TrackId> {
    queue.tracks().map(|track| track.id().clone()).collect()
}

fn unavailable(error: impl ToString) -> CatalogError {
    CatalogError::Unavailable(error.to_string())
}

/// The radio of the album while it has something new, those of the tracks otherwise.
fn mixes<C>(catalog: &C, seeds: &Seeds, queued: &HashSet<TrackId>) -> Mixes
where
    C: TrackCatalog + Clone + Send,
{
    if let Some(album) = &seeds.album {
        match catalog.album_radio(album) {
            Ok(mix) if mix.iter().any(|track| !queued.contains(track.id())) => {
                return Ok(vec![mix]);
            }
            Ok(_) => {}
            Err(error) => log::warn!("album radio not loaded: {error}"),
        }
    }
    let answers: Vec<_> = thread::scope(|scope| {
        let asked: Vec<_> = seeds
            .tracks
            .iter()
            .map(|seed| {
                let catalog = catalog.clone();
                scope.spawn(move || catalog.radio(seed))
            })
            .collect();
        asked
            .into_iter()
            .map(|asked| {
                asked
                    .join()
                    .unwrap_or_else(|_| Err(unavailable("the radio failed")))
            })
            .collect()
    });
    let mut mixes = Vec::new();
    let mut failure = None;
    for answer in answers {
        match answer {
            Ok(mix) => mixes.push(mix),
            Err(error) => {
                log::warn!("radio not loaded: {error}");
                failure = Some(error);
            }
        }
    }
    match failure {
        Some(error) if mixes.is_empty() => Err(error),
        _ => Ok(mixes),
    }
}
