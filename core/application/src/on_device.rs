use std::collections::HashSet;

use orpheus_domain::{DownloadLibrary, LibraryError, Track, TrackId, is_on_device};

/// What is on the device, and what is on its way there.
pub struct OnDevice<L> {
    library: L,
    /// Asked to be downloaded and not there yet.
    arriving: HashSet<TrackId>,
}

impl<L: DownloadLibrary> OnDevice<L> {
    pub(crate) fn new(library: L) -> Self {
        Self {
            library,
            arriving: HashSet::new(),
        }
    }

    /// The downloaded tracks, most recent first.
    pub fn tracks(&self) -> Result<Vec<Track>, LibraryError> {
        self.library.downloads()
    }

    pub fn ids(&self) -> Result<HashSet<TrackId>, LibraryError> {
        let tracks = self.tracks()?;
        Ok(tracks.iter().map(|track| track.id().clone()).collect())
    }

    pub(crate) fn arrived(&mut self, track: &TrackId) {
        self.arriving.remove(track);
    }

    /// For a list on the device to stay so, a track joining it has to be downloaded.
    /// Returns it when so, `listed` being the list before it joined.
    pub(crate) fn download_due(
        &mut self,
        listed: &[Track],
        joining: Track,
    ) -> Result<Option<Track>, LibraryError> {
        let downloaded = self.ids()?;
        let stays = is_on_device(listed, |id| {
            downloaded.contains(id) || self.arriving.contains(id)
        });
        if !stays || downloaded.contains(joining.id()) {
            return Ok(None);
        }
        self.arriving.insert(joining.id().clone());
        Ok(Some(joining))
    }

    /// What a list kept on the device lacks, to stay so.
    pub(crate) fn download_missing(
        &mut self,
        listed: Vec<Track>,
    ) -> Result<Vec<Track>, LibraryError> {
        let downloaded = self.ids()?;
        Ok(listed
            .into_iter()
            .filter(|track| !downloaded.contains(track.id()))
            .filter(|track| self.arriving.insert(track.id().clone()))
            .collect())
    }
}
