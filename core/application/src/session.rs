use std::collections::HashSet;

use orpheus_domain::{
    Album, AlbumId, AlbumPage, Artist, ArtistId, ArtistPage, AudioPlayer, CatalogError,
    CollectionLibrary, Discography, DownloadLibrary, HistoryError, LibraryError, ListeningHistory,
    PlaylistId, PlaylistLibrary, PlaylistName, Queue, Randomness, Repeat, ResumeMemory,
    StreamResolver, Track, TrackCatalog, TrackId, Volume, VolumeControl, VolumeMemory,
    is_on_device,
};

use crate::edit_collection::EditCollection;
use crate::edit_playlists::EditPlaylists;
use crate::keep_resume_point::KeepResumePoint;
use crate::log_listens::LogListens;
use crate::play_queue::{PlayQueue, PlayQueueError};
use crate::play_track::PlayTrack;
use crate::search_tracks::SearchTracks;

/// How many tracks of a list are resolved before one is picked.
const READY_AHEAD: usize = 3;

pub use error::SessionError;

mod error;

/// What the queue was started from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// The query of the results.
    Search(String),
    /// Without a name for the liked songs.
    Playlist {
        id: PlaylistId,
        name: Option<PlaylistName>,
    },
    Downloads,
    /// The popular tracks of an artist, by name.
    Artist(String),
    /// The title of an album.
    Album(String),
}

/// What a listener does in any interface: it keeps the results of the last search and
/// ties the use cases together.
pub struct Session<C, R, P, N, L> {
    pub play_track: PlayTrack<R, P>,
    pub playlists: EditPlaylists<L>,
    pub collection: EditCollection<L>,
    play_queue: PlayQueue<C, N>,
    search_tracks: SearchTracks<C>,
    discography: C,
    log_listens: LogListens<L>,
    resume_point: KeepResumePoint<L>,
    /// What is kept between launches.
    library: L,
    /// The last search, which results are picked from by position.
    results: Vec<Track>,
    /// What the results answer.
    query: String,
    source: Option<Origin>,
    /// The shuffle chosen on the player, for what has no choice of its own.
    shuffle: bool,
    /// The tracks of the list last opened, which can be picked from too.
    opened: Vec<Track>,
    /// Asked to be downloaded and not there yet.
    arriving: HashSet<TrackId>,
    found_artists: Vec<Artist>,
    found_albums: Vec<Album>,
    /// The pages last opened, kept so that playing from one does not load it again.
    artist_page: Option<ArtistPage>,
    album_page: Option<AlbumPage>,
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
            play_track: PlayTrack::new(resolver, player),
            playlists: EditPlaylists::new(library.clone()),
            collection: EditCollection::new(library.clone()),
            play_queue: PlayQueue::new(catalog.clone(), randomness),
            search_tracks: SearchTracks::new(catalog.clone()),
            discography: catalog,
            log_listens: LogListens::new(library.clone()),
            resume_point: KeepResumePoint::new(library.clone()),
            library,
            results: Vec::new(),
            query: String::new(),
            source: None,
            shuffle: false,
            opened: Vec::new(),
            arriving: HashSet::new(),
            found_artists: Vec::new(),
            found_albums: Vec::new(),
            artist_page: None,
            album_page: None,
        }
    }

    pub fn results(&self) -> &[Track] {
        &self.results
    }

    pub fn found_artists(&self) -> &[Artist] {
        &self.found_artists
    }

    pub fn found_albums(&self) -> &[Album] {
        &self.found_albums
    }

    /// Later searches leave it as it is.
    pub fn source(&self) -> Option<&Origin> {
        self.source.as_ref()
    }

    pub fn queue(&self) -> &Queue {
        self.play_queue.queue()
    }

    pub fn search(&mut self, query: &str) -> Result<(), CatalogError> {
        let found = self.search_tracks.run(query)?;
        self.results = found.tracks;
        self.found_artists = found.artists;
        self.found_albums = found.albums;
        query.clone_into(&mut self.query);
        self.play_track.preload(&self.results);
        Ok(())
    }

    /// Plays one result, which the radio follows.
    pub fn play(&mut self, index: usize) -> Result<(), SessionError> {
        let track = self.result(index)?;
        self.play_queue
            .play(vec![track], Some(0), self.shuffle, &mut self.play_track)?;
        self.source = Some(self.searched());
        Ok(())
    }

    /// Plays the results as a playlist.
    pub fn play_from(&mut self, index: usize) -> Result<(), SessionError> {
        if index >= self.results.len() {
            return Err(SessionError::UnknownResult);
        }
        let results = self.results.clone();
        self.play_queue
            .play(results, Some(index), self.shuffle, &mut self.play_track)?;
        self.source = Some(self.searched());
        Ok(())
    }

    /// Returns whether the track started, which happens when nothing was queued.
    pub fn add(&mut self, index: usize) -> Result<bool, SessionError> {
        let track = self.result(index)?;
        let started = self.play_queue.add(track, &mut self.play_track)?;
        if started {
            self.source = Some(self.searched());
        }
        Ok(started)
    }

    /// Queues a track that is shown somewhere. Returns whether it started.
    pub fn add_track(&mut self, track_id: &str) -> Result<bool, SessionError> {
        let track = self.shown_track(track_id)?;
        Ok(self.play_queue.add(track, &mut self.play_track)?)
    }

    /// The tracks of a playlist, to show them.
    pub fn open_playlist(&mut self, playlist: &PlaylistId) -> Result<&[Track], SessionError> {
        self.opened = self.playlists.tracks(playlist)?;
        self.get_ready(&self.opened);
        Ok(&self.opened)
    }

    /// Plays a playlist, shuffled or not as it asks. Without a track chosen, it is
    /// heard from its beginning.
    pub fn play_playlist(
        &mut self,
        playlist: &PlaylistId,
        index: Option<usize>,
    ) -> Result<(), SessionError> {
        let tracks = self.playlists.tracks(playlist)?;
        let listed = self
            .playlists
            .all()?
            .into_iter()
            .find(|listed| listed.id == *playlist);
        let shuffled = listed.as_ref().is_some_and(|listed| listed.shuffled);
        let source = Origin::Playlist {
            id: playlist.clone(),
            name: listed.and_then(|listed| listed.name),
        };
        self.play_list(tracks, index, shuffled, source)
    }

    /// Applies at once when it is the playlist being heard.
    pub fn set_playlist_shuffle(
        &mut self,
        playlist: &PlaylistId,
        shuffled: bool,
    ) -> Result<(), SessionError> {
        self.playlists.set_shuffle(playlist, shuffled)?;
        if matches!(&self.source, Some(Origin::Playlist { id, .. }) if id == playlist) {
            self.play_queue.set_shuffle(shuffled, &self.play_track);
        }
        Ok(())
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
        track_id: &str,
        to: usize,
    ) -> Result<(), SessionError> {
        let track = self.shown_track(track_id)?;
        Ok(self.playlists.move_track(playlist, &track.id, to)?)
    }

    pub fn skip_to_in_queue(&mut self, position: usize) -> Result<(), PlayQueueError> {
        self.play_queue.skip_to(position, &mut self.play_track)
    }

    pub fn remove_from_queue(&mut self, position: usize) -> Result<(), PlayQueueError> {
        self.play_queue.remove(position, &self.play_track)
    }

    pub fn move_in_queue(&mut self, from: usize, to: usize) -> Result<(), PlayQueueError> {
        self.play_queue.move_track(from, to, &self.play_track)
    }

    pub fn open_artist(&mut self, id: &ArtistId) -> Result<&ArtistPage, CatalogError> {
        let page = match self.artist_page.take() {
            Some(page) if page.artist.id == *id => page,
            _ => self.discography.artist(id)?,
        };
        self.get_ready(&page.tracks);
        Ok(self.artist_page.insert(page))
    }

    pub fn open_album(&mut self, id: &AlbumId) -> Result<&AlbumPage, CatalogError> {
        let page = match self.album_page.take() {
            Some(page) if page.album.id == *id => page,
            _ => self.discography.album(id)?,
        };
        self.get_ready(&page.tracks);
        Ok(self.album_page.insert(page))
    }

    pub fn play_artist(&mut self, id: &ArtistId, index: usize) -> Result<(), SessionError> {
        let page = self.open_artist(id).map_err(PlayQueueError::from)?;
        let (tracks, name) = (page.tracks.clone(), page.artist.name.clone());
        self.play_list(tracks, Some(index), self.shuffle, Origin::Artist(name))
    }

    pub fn play_album(&mut self, id: &AlbumId, index: usize) -> Result<(), SessionError> {
        let page = self.open_album(id).map_err(PlayQueueError::from)?;
        let (tracks, title) = (page.tracks.clone(), page.album.title.clone());
        self.play_list(tracks, Some(index), self.shuffle, Origin::Album(title))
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

    /// The downloaded tracks, most recent first.
    pub fn downloads(&self) -> Result<Vec<Track>, LibraryError> {
        self.library.downloads()
    }

    pub fn play_downloads(&mut self, index: usize) -> Result<(), SessionError> {
        let tracks = self.library.downloads()?;
        self.play_list(tracks, Some(index), self.shuffle, Origin::Downloads)
    }

    /// To call when the network comes or goes: offline, only what is on the device plays.
    pub fn set_online(&mut self, online: bool) -> Result<(), LibraryError> {
        let on_device = if online {
            None
        } else {
            let kept = self.library.downloads()?;
            Some(kept.into_iter().map(|track| track.id).collect())
        };
        self.play_track.limit_to(on_device);
        Ok(())
    }

    /// To call once a track was downloaded or removed: it is played from elsewhere.
    pub fn download_moved(&mut self, track: &TrackId) {
        self.arriving.remove(track);
        self.play_track.forget_stream(track);
        if self.play_track.offline() {
            // A library that cannot be read leaves what was known.
            let _ = self.set_online(false);
        }
    }

    /// Returns the track to download, for a playlist on the device to stay so.
    pub fn add_to_playlist(
        &mut self,
        playlist: &PlaylistId,
        track_id: &str,
    ) -> Result<Option<Track>, SessionError> {
        let track = self.shown_track(track_id)?;
        let downloads = self.library.downloads()?;
        let downloaded: HashSet<&TrackId> = downloads.iter().map(|kept| &kept.id).collect();
        let stays = is_on_device(&self.playlists.tracks(playlist)?, |id| {
            downloaded.contains(id) || self.arriving.contains(id)
        });
        self.playlists.add(playlist, &track)?;
        if !stays || downloaded.contains(&track.id) {
            return Ok(None);
        }
        self.arriving.insert(track.id.clone());
        Ok(Some(track))
    }

    pub fn remove_from_playlist(
        &mut self,
        playlist: &PlaylistId,
        track_id: &str,
    ) -> Result<(), SessionError> {
        let track = self.shown_track(track_id)?;
        Ok(self.playlists.remove(playlist, &track.id)?)
    }

    /// What the quick add button does.
    pub fn like(&mut self, track_id: &str) -> Result<Option<Track>, SessionError> {
        self.add_to_playlist(&PlaylistId::liked(), track_id)
    }

    /// A track shown somewhere: in a list, the results, the queue or the history.
    pub fn shown_track(&self, track_id: &str) -> Result<Track, SessionError> {
        let is_it = |track: &&Track| track.id.to_string() == track_id;
        let artist_tracks = self.artist_page.iter().flat_map(|page| &page.tracks);
        let album_tracks = self.album_page.iter().flat_map(|page| &page.tracks);
        let shown = self
            .opened
            .iter()
            .chain(artist_tracks)
            .chain(album_tracks)
            .chain(&self.results)
            .chain(self.queue().tracks())
            .chain(self.play_track.current())
            .find(is_it);
        if let Some(track) = shown {
            return Ok(track.clone());
        }
        let liked = self.playlists.tracks(&PlaylistId::liked())?;
        let downloads = self.downloads()?;
        self.recent_tracks()?
            .iter()
            .chain(&liked)
            .chain(&downloads)
            .find(is_it)
            .cloned()
            .ok_or(SessionError::UnknownTrack)
    }

    pub fn toggle_pause(&mut self) -> Result<(), PlayQueueError> {
        self.play_queue.toggle_pause(&mut self.play_track)
    }

    /// To call once at launch: what was last heard waits, paused, where it was left.
    pub fn restore_resume_point(&mut self) -> Result<(), SessionError> {
        if let Some(point) = self.resume_point.remembered()? {
            self.play_queue
                .cue(point.track, point.position, &mut self.play_track)?;
        }
        Ok(())
    }

    /// To call regularly, so that the next launch starts where this one stops.
    pub fn keep_resume_point(&mut self) -> Result<(), LibraryError> {
        let position = self.play_track.position();
        self.resume_point
            .observe(self.play_track.current(), position)
    }

    /// Returns whether another track started.
    pub fn play_next(&mut self) -> Result<bool, PlayQueueError> {
        self.play_queue.next(&mut self.play_track)
    }

    pub fn previous(&mut self) -> Result<(), PlayQueueError> {
        self.play_queue.previous(&mut self.play_track)
    }

    /// To call regularly. Returns whether another track started.
    pub fn advance_if_finished(&mut self) -> Result<bool, PlayQueueError> {
        self.play_queue.advance_if_finished(&mut self.play_track)
    }

    pub fn set_shuffle(&mut self, shuffled: bool) {
        self.shuffle = shuffled;
        self.play_queue.set_shuffle(shuffled, &self.play_track);
    }

    pub fn set_repeat(&mut self, repeat: Repeat) {
        self.play_queue.set_repeat(repeat, &self.play_track);
    }

    /// To call regularly, so that what is heard gets into the history. Returns whether
    /// the recent tracks changed.
    pub fn log_listen(&mut self) -> Result<bool, HistoryError> {
        let position = self.play_track.position();
        self.log_listens
            .observe(self.play_track.current_play(), position)
    }

    /// Stops for good, recording what was being heard.
    pub fn close(&mut self) -> Result<(), HistoryError> {
        let logged = self.log_listen();
        // Losing the place to resume from is no reason to lose the history too.
        let _ = self.keep_resume_point();
        self.play_track.stop();
        logged?;
        self.log_listens.finish().map(drop)
    }

    pub fn recent_tracks(&self) -> Result<Vec<Track>, HistoryError> {
        self.log_listens.recent_tracks()
    }

    /// Resolves the first tracks of a list shown, so that they start at once.
    pub fn get_ready(&self, tracks: &[Track]) {
        for track in tracks.iter().take(READY_AHEAD) {
            self.play_track.preload_one(track);
        }
    }

    /// Plays a track of the history again, which the radio follows.
    pub fn play_recent(&mut self, track_id: &str) -> Result<(), SessionError> {
        let recent = self.recent_tracks()?;
        let track = recent
            .into_iter()
            .find(|track| track.id.to_string() == track_id)
            .ok_or(SessionError::UnknownTrack)?;
        self.play_queue
            .play(vec![track], Some(0), self.shuffle, &mut self.play_track)?;
        self.source = None;
        Ok(())
    }

    fn play_list(
        &mut self,
        tracks: Vec<Track>,
        index: Option<usize>,
        shuffled: bool,
        source: Origin,
    ) -> Result<(), SessionError> {
        if index.unwrap_or(0) >= tracks.len() {
            return Err(SessionError::UnknownTrack);
        }
        self.play_queue
            .play(tracks, index, shuffled, &mut self.play_track)?;
        self.source = Some(source);
        Ok(())
    }

    fn searched(&self) -> Origin {
        Origin::Search(self.query.clone())
    }

    fn result(&self, index: usize) -> Result<Track, SessionError> {
        self.results
            .get(index)
            .cloned()
            .ok_or(SessionError::UnknownResult)
    }
}

/// Where the player has a volume of its own.
impl<C, R, P: VolumeControl, N, L: VolumeMemory> Session<C, R, P, N, L>
where
    R: StreamResolver + Send + Sync + 'static,
    P: AudioPlayer,
{
    /// To call once at launch.
    pub fn restore_volume(&mut self) -> Result<(), SessionError> {
        if let Some(volume) = self.library.remembered_volume()? {
            self.play_track.set_volume(volume)?;
        }
        Ok(())
    }

    pub fn set_volume(&mut self, volume: Volume) -> Result<(), SessionError> {
        self.play_track.set_volume(volume)?;
        Ok(self.library.remember_volume(volume)?)
    }
}
