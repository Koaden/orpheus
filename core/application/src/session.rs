use orpheus_domain::{
    AlbumId, AlbumPage, ArtistId, ArtistPage, AudioPlayer, CatalogError, CollectionLibrary,
    Discography, DownloadLibrary, LibraryError, ListeningHistory, PlaylistId, PlaylistLibrary,
    PlaylistName, Queue, Randomness, ResumeMemory, StreamResolver, Track, TrackCatalog, TrackId,
};

use crate::browsing::Browsing;
use crate::edit_collection::EditCollection;
use crate::edit_playlists::{EditPlaylists, ListedPlaylist};
use crate::keep_resume_point::KeepResumePoint;
use crate::log_listens::LogListens;
use crate::on_device::OnDevice;
use crate::play_queue::{PlayQueue, PlayQueueError};
use crate::play_track::PlayTrack;

/// How many tracks of a list are resolved before one is picked.
const READY_AHEAD: usize = 3;

pub use error::SessionError;
pub use playing::Origin;

mod error;
mod listening;
mod playing;

/// What a listener does in any interface: it ties the use cases together, where one
/// needs what another holds.
pub struct Session<C, R, P, N, L> {
    pub browsing: Browsing<C>,
    pub playlists: EditPlaylists<L>,
    pub collection: EditCollection<L>,
    pub on_device: OnDevice<L>,
    play_queue: PlayQueue<C, R, P, N>,
    log_listens: LogListens<L>,
    resume_point: KeepResumePoint<L>,
    /// What is kept between launches.
    library: L,
    source: Option<Origin>,
    /// The shuffle chosen on the player, for what has no choice of its own.
    shuffle: bool,
    /// The tracks of the list last opened, which can be picked from too.
    opened: Vec<Track>,
}

impl<C, R, P, N, L> Session<C, R, P, N, L>
where
    C: TrackCatalog + Discography + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
    N: Randomness,
    L: ListeningHistory
        + PlaylistLibrary
        + DownloadLibrary
        + CollectionLibrary
        + ResumeMemory
        + Clone,
{
    pub fn new(catalog: C, resolver: R, player: P, randomness: N, library: L) -> Self {
        Self {
            browsing: Browsing::new(catalog.clone()),
            playlists: EditPlaylists::new(library.clone()),
            collection: EditCollection::new(library.clone()),
            on_device: OnDevice::new(library.clone()),
            play_queue: PlayQueue::new(catalog, PlayTrack::new(resolver, player), randomness),
            log_listens: LogListens::new(library.clone()),
            resume_point: KeepResumePoint::new(library.clone()),
            library,
            source: None,
            shuffle: false,
            opened: Vec::new(),
        }
    }

    /// The track being heard.
    pub fn play_track(&self) -> &PlayTrack<R, P> {
        self.play_queue.track()
    }

    /// To seek or stop without moving in the queue.
    pub fn play_track_mut(&mut self) -> &mut PlayTrack<R, P> {
        self.play_queue.track_mut()
    }

    /// Later searches leave it as it is.
    pub fn source(&self) -> Option<&Origin> {
        self.source.as_ref()
    }

    pub fn queue(&self) -> &Queue {
        self.play_queue.queue()
    }

    pub fn search(&mut self, query: &str) -> Result<(), CatalogError> {
        let results = self.browsing.search(query)?;
        self.play_queue.track().preload(results);
        Ok(())
    }

    pub fn open_artist(&mut self, id: &ArtistId) -> Result<&ArtistPage, CatalogError> {
        let page = self.browsing.artist(id)?;
        get_ready(self.play_queue.track(), &page.tracks);
        Ok(page)
    }

    pub fn open_album(&mut self, id: &AlbumId) -> Result<&AlbumPage, CatalogError> {
        let page = self.browsing.album(id)?;
        get_ready(self.play_queue.track(), &page.tracks);
        Ok(page)
    }

    pub fn follow_artist(&mut self, id: &ArtistId) -> Result<(), SessionError> {
        let page = self.open_artist(id).map_err(PlayQueueError::from)?;
        let artist = page.artist.clone();
        Ok(self.collection.follow(&artist)?)
    }

    pub fn save_album(&mut self, id: &AlbumId) -> Result<(), SessionError> {
        let page = self.open_album(id).map_err(PlayQueueError::from)?;
        let album = page.album.clone();
        Ok(self.collection.save(&album)?)
    }

    /// Every playlist, saying which hold the track asked about.
    pub fn listed_playlists(
        &self,
        asked: Option<&TrackId>,
    ) -> Result<Vec<ListedPlaylist>, LibraryError> {
        self.playlists.listed(asked, &self.on_device.ids()?)
    }

    /// The tracks of a playlist, to show them.
    pub fn open_playlist(&mut self, playlist: &PlaylistId) -> Result<&[Track], SessionError> {
        self.opened = self.playlists.tracks(playlist)?;
        self.get_ready(&self.opened);
        Ok(&self.opened)
    }

    pub fn rename_playlist(
        &mut self,
        playlist: &PlaylistId,
        name: &str,
    ) -> Result<(), SessionError> {
        self.playlists.rename(playlist, name)?;
        if let Some(Origin::Playlist { id, name: heard }) = &mut self.source
            && id == playlist
        {
            *heard = PlaylistName::new(name).ok();
        }
        Ok(())
    }

    pub fn move_in_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
        to: usize,
    ) -> Result<(), SessionError> {
        Ok(self.playlists.move_track(playlist, track, to)?)
    }

    /// Returns the track to download, for a playlist on the device to stay so.
    pub fn add_to_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
    ) -> Result<Option<Track>, SessionError> {
        let track = self.shown_track(track)?;
        let listed = self.playlists.tracks(playlist)?;
        self.playlists.add(playlist, &track)?;
        Ok(self.on_device.download_due(&listed, track)?)
    }

    pub fn remove_from_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
    ) -> Result<(), SessionError> {
        Ok(self.playlists.remove(playlist, track)?)
    }

    /// What the quick add button does.
    pub fn like(&mut self, track: &TrackId) -> Result<Option<Track>, SessionError> {
        self.add_to_playlist(&PlaylistId::liked(), track)
    }

    /// A track shown somewhere: in a list, the results, the queue or the history.
    pub fn shown_track(&self, id: &TrackId) -> Result<Track, SessionError> {
        let is_it = |track: &&Track| track.id() == id;
        let shown = self
            .opened
            .iter()
            .chain(self.browsing.shown())
            .chain(self.queue().tracks())
            .chain(self.play_track().current())
            .find(is_it);
        if let Some(track) = shown {
            return Ok(track.clone());
        }
        let liked = self.playlists.tracks(&PlaylistId::liked())?;
        let downloads = self.on_device.tracks()?;
        self.recent_tracks()?
            .iter()
            .chain(&liked)
            .chain(&downloads)
            .find(is_it)
            .cloned()
            .ok_or(SessionError::UnknownTrack)
    }

    /// To call when the network comes or goes: offline, only what is on the device plays.
    pub fn set_online(&mut self, online: bool) -> Result<(), LibraryError> {
        let on_device = if online {
            None
        } else {
            Some(self.on_device.ids()?)
        };
        self.play_track_mut().limit_to(on_device);
        Ok(())
    }

    /// To call once a track was downloaded or removed: it is played from elsewhere.
    pub fn download_moved(&mut self, track: &TrackId) {
        self.on_device.arrived(track);
        self.play_track_mut().forget_stream(track);
        if self.play_track().offline() {
            // A library that cannot be read leaves what was known.
            if let Err(error) = self.set_online(false) {
                log::warn!("downloads not read: {error}");
            }
        }
    }

    /// Resolves the first tracks of a list shown, so that they start at once.
    pub fn get_ready(&self, tracks: &[Track]) {
        get_ready(self.play_queue.track(), tracks);
    }
}

/// Apart from the session, for a page it is lending.
fn get_ready<R, P>(play_track: &PlayTrack<R, P>, tracks: &[Track])
where
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
{
    for track in tracks.iter().take(READY_AHEAD) {
        play_track.preload_one(track);
    }
}
