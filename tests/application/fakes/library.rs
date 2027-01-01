use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use orpheus_domain::{
    Album, AlbumId, AlbumSuggestions, Artist, ArtistId, CollectionLibrary, DownloadLibrary,
    GenreSuggestions, Heard, HistoryError, KeptMix, LibraryError, Listen, ListeningHistory,
    MixLink, PlayLog, Played, Playlist, PlaylistArt, PlaylistId, PlaylistLibrary, PlaylistName,
    PlaylistPicture, QueueSnapshot, ResumeMemory, ResumePoint, SearchLog, SearchPick,
    SuggestionCache, Track, TrackId, Volume, VolumeMemory,
};
use orpheus_tests::playlist_id;

use super::MemoryDownloads;

type Named = (PlaylistId, Option<PlaylistName>);

#[derive(Clone, Default)]
pub struct MemoryLibrary {
    pub playlists: Rc<RefCell<Vec<Named>>>,
    pub saved: Rc<RefCell<Vec<(PlaylistId, Track)>>>,
    pictures: Rc<RefCell<Vec<(PlaylistId, PlaylistPicture)>>>,
    links: Rc<RefCell<Vec<(PlaylistId, MixLink)>>>,
    shuffled: Rc<RefCell<Vec<PlaylistId>>>,
    pub volume: Rc<RefCell<Option<Volume>>>,
    pub resume: Rc<RefCell<Option<ResumePoint>>>,
    queue: Rc<RefCell<Option<QueueSnapshot>>>,
    pub downloads: MemoryDownloads,
    listens: Rc<RefCell<Vec<Listen>>>,
    /// What was started or recorded, oldest first.
    heard_tracks: Rc<RefCell<Vec<Track>>>,
    held: Rc<RefCell<Option<Listen>>>,
    played: Rc<RefCell<Vec<Played>>>,
    picked: Rc<RefCell<Vec<SearchPick>>>,
    artists: Rc<RefCell<Vec<Artist>>>,
    albums: Rc<RefCell<Vec<Album>>>,
    suggested: Rc<RefCell<Option<AlbumSuggestions>>>,
    mixes: Rc<RefCell<Vec<KeptMix>>>,
    genres: Rc<RefCell<Option<GenreSuggestions>>>,
}

impl MemoryLibrary {
    /// The track and the seconds heard of each listen, oldest first.
    pub fn recorded(&self) -> Vec<(String, u64)> {
        let listens = self.listens.borrow();
        listens
            .iter()
            .map(|listen| (listen.track.id().to_string(), listen.listened.as_secs()))
            .collect()
    }

    /// The seconds of the listen held.
    pub fn held(&self) -> Option<u64> {
        let held = self.held.borrow();
        held.as_ref().map(|listen| listen.listened.as_secs())
    }
}

impl ListeningHistory for MemoryLibrary {
    fn record_start(&mut self, track: &Track) -> Result<(), HistoryError> {
        self.heard_tracks.borrow_mut().push(track.clone());
        Ok(())
    }

    fn record(&mut self, listen: &Listen) -> Result<(), HistoryError> {
        self.held.take();
        self.listens.borrow_mut().push(listen.clone());
        self.heard_tracks.borrow_mut().push(listen.track.clone());
        Ok(())
    }

    fn hold(&mut self, listen: &Listen) -> Result<(), HistoryError> {
        self.held.replace(Some(listen.clone()));
        Ok(())
    }

    fn recent_tracks(&self, limit: usize) -> Result<Vec<Track>, HistoryError> {
        let mut recent: Vec<Track> = Vec::new();
        for track in self.heard_tracks.borrow().iter().rev() {
            if !recent.contains(track) {
                recent.push(track.clone());
            }
        }
        recent.truncate(limit);
        Ok(recent)
    }

    fn listens(&self, limit: usize) -> Result<Vec<Heard>, HistoryError> {
        let listens = self.listens.borrow();
        let heard = listens.iter().rev().take(limit).map(|listen| Heard {
            track: listen.track.clone(),
            listened: listen.listened,
        });
        Ok(heard.collect())
    }
}

impl PlayLog for MemoryLibrary {
    fn log_played(&mut self, played: &Played) -> Result<(), LibraryError> {
        let mut log = self.played.borrow_mut();
        log.retain(|kept| kept != played);
        log.insert(0, played.clone());
        Ok(())
    }

    fn played(&self) -> Result<Vec<Played>, LibraryError> {
        Ok(self.played.borrow().clone())
    }
}

impl SearchLog for MemoryLibrary {
    fn log_picked(&mut self, pick: &SearchPick) -> Result<(), LibraryError> {
        let mut log = self.picked.borrow_mut();
        log.retain(|kept| kept != pick);
        log.insert(0, pick.clone());
        Ok(())
    }

    fn picked(&self) -> Result<Vec<SearchPick>, LibraryError> {
        Ok(self.picked.borrow().clone())
    }
}

impl VolumeMemory for MemoryLibrary {
    fn remembered_volume(&self) -> Result<Option<Volume>, LibraryError> {
        Ok(*self.volume.borrow())
    }

    fn remember_volume(&mut self, volume: Volume) -> Result<(), LibraryError> {
        self.volume.replace(Some(volume));
        Ok(())
    }
}

impl ResumeMemory for MemoryLibrary {
    fn remembered_resume_point(&self) -> Result<Option<ResumePoint>, LibraryError> {
        Ok(self.resume.borrow().clone())
    }

    fn remember_resume_point(&mut self, point: &ResumePoint) -> Result<(), LibraryError> {
        self.resume.replace(Some(point.clone()));
        Ok(())
    }

    fn remembered_queue(&self) -> Result<Option<QueueSnapshot>, LibraryError> {
        Ok(self.queue.borrow().clone())
    }

    fn remember_queue(&mut self, queue: &QueueSnapshot) -> Result<(), LibraryError> {
        self.queue.replace(Some(queue.clone()));
        Ok(())
    }
}

impl PlaylistLibrary for MemoryLibrary {
    fn playlists(&self) -> Result<Vec<Playlist>, LibraryError> {
        let liked = (PlaylistId::liked(), None);
        Ok(std::iter::once(liked)
            .chain(self.playlists.borrow().clone())
            .map(|(id, name)| {
                let tracks = self.playlist_tracks(&id).unwrap_or_default();
                let pictures = self.pictures.borrow();
                let mix = self.links.borrow();
                let mix = mix.iter().find(|(tied, _)| *tied == id);
                let mix = mix.map(|(_, mix)| mix.clone());
                let picture = pictures.iter().find(|(pictured, _)| *pictured == id);
                let art = PlaylistArt::of_playlist(
                    picture.map(|(_, picture)| picture.clone()),
                    mix.as_ref(),
                    tracks.iter().filter_map(|track| track.cover.clone()),
                );
                Playlist {
                    shuffled: self.shuffled.borrow().contains(&id),
                    id,
                    name,
                    size: tracks.len(),
                    art,
                    mix,
                }
            })
            .collect())
    }

    fn playlist_tracks(&self, playlist: &PlaylistId) -> Result<Vec<Track>, LibraryError> {
        Ok(self
            .saved
            .borrow()
            .iter()
            .filter(|(id, _)| id == playlist)
            .map(|(_, track)| track.clone())
            .collect())
    }

    fn create_playlist(&mut self, name: &PlaylistName) -> Result<PlaylistId, LibraryError> {
        let id = playlist_id(format!("playlist-{}", self.playlists.borrow().len()));
        self.playlists
            .borrow_mut()
            .push((id.clone(), Some(name.clone())));
        Ok(id)
    }

    fn delete_playlist(&mut self, playlist: &PlaylistId) -> Result<(), LibraryError> {
        self.playlists.borrow_mut().retain(|(id, _)| id != playlist);
        self.saved.borrow_mut().retain(|(id, _)| id != playlist);
        self.pictures.borrow_mut().retain(|(id, _)| id != playlist);
        self.links.borrow_mut().retain(|(id, _)| id != playlist);
        Ok(())
    }

    fn set_playlist_mix(
        &mut self,
        playlist: &PlaylistId,
        mix: &MixLink,
    ) -> Result<(), LibraryError> {
        self.links
            .borrow_mut()
            .push((playlist.clone(), mix.clone()));
        Ok(())
    }

    fn rename_playlist(
        &mut self,
        playlist: &PlaylistId,
        name: &PlaylistName,
    ) -> Result<(), LibraryError> {
        for (id, kept) in self.playlists.borrow_mut().iter_mut() {
            if id == playlist {
                *kept = Some(name.clone());
            }
        }
        Ok(())
    }

    fn set_playlist_shuffle(
        &mut self,
        playlist: &PlaylistId,
        shuffled: bool,
    ) -> Result<(), LibraryError> {
        let mut kept = self.shuffled.borrow_mut();
        kept.retain(|id| id != playlist);
        kept.extend(shuffled.then(|| playlist.clone()));
        Ok(())
    }

    fn move_in_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
        to: usize,
    ) -> Result<(), LibraryError> {
        let mut saved = self.saved.borrow_mut();
        let (mut held, others): (Vec<_>, Vec<_>) =
            saved.drain(..).partition(|(id, _)| id == playlist);
        if let Some(from) = held.iter().position(|(_, kept)| kept.id() == track) {
            let moved = held.remove(from);
            held.insert(to.min(held.len()), moved);
        }
        saved.extend(others);
        saved.extend(held);
        Ok(())
    }

    fn set_playlist_picture(
        &mut self,
        playlist: &PlaylistId,
        picture: Option<&PlaylistPicture>,
    ) -> Result<(), LibraryError> {
        let mut pictures = self.pictures.borrow_mut();
        pictures.retain(|(id, _)| id != playlist);
        pictures.extend(picture.map(|picture| (playlist.clone(), picture.clone())));
        Ok(())
    }

    fn add_to_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &Track,
    ) -> Result<(), LibraryError> {
        let held = self.playlist_tracks(playlist)?;
        if !held.iter().any(|kept| kept.id() == track.id()) {
            self.saved
                .borrow_mut()
                .push((playlist.clone(), track.clone()));
        }
        Ok(())
    }

    fn remove_from_playlist(
        &mut self,
        playlist: &PlaylistId,
        track: &TrackId,
    ) -> Result<(), LibraryError> {
        self.saved
            .borrow_mut()
            .retain(|(id, kept)| id != playlist || kept.id() != track);
        Ok(())
    }
}

impl DownloadLibrary for MemoryLibrary {
    fn downloads(&self) -> Result<Vec<Track>, LibraryError> {
        self.downloads.downloads()
    }

    fn downloaded_file(&self, track: &TrackId) -> Result<Option<PathBuf>, LibraryError> {
        self.downloads.downloaded_file(track)
    }

    fn keep_download(&mut self, track: &Track, file: &Path) -> Result<(), LibraryError> {
        self.downloads.keep_download(track, file)
    }

    fn forget_download(&mut self, track: &TrackId) -> Result<(), LibraryError> {
        self.downloads.forget_download(track)
    }
}

impl CollectionLibrary for MemoryLibrary {
    fn followed_artists(&self) -> Result<Vec<Artist>, LibraryError> {
        Ok(self.artists.borrow().clone())
    }

    fn follow_artist(&mut self, artist: &Artist) -> Result<(), LibraryError> {
        self.artists.borrow_mut().push(artist.clone());
        Ok(())
    }

    fn unfollow_artist(&mut self, artist: &ArtistId) -> Result<(), LibraryError> {
        self.artists.borrow_mut().retain(|kept| kept.id != *artist);
        Ok(())
    }

    fn saved_albums(&self) -> Result<Vec<Album>, LibraryError> {
        Ok(self.albums.borrow().clone())
    }

    fn save_album(&mut self, album: &Album) -> Result<(), LibraryError> {
        self.albums.borrow_mut().push(album.clone());
        Ok(())
    }

    fn remove_album(&mut self, album: &AlbumId) -> Result<(), LibraryError> {
        self.albums.borrow_mut().retain(|kept| kept.id != *album);
        Ok(())
    }
}

impl SuggestionCache for MemoryLibrary {
    fn album_suggestions(&self) -> Result<Option<AlbumSuggestions>, LibraryError> {
        Ok(self.suggested.borrow().clone())
    }

    fn keep_album_suggestions(
        &mut self,
        suggestions: &AlbumSuggestions,
    ) -> Result<(), LibraryError> {
        self.suggested.replace(Some(suggestions.clone()));
        Ok(())
    }

    fn genre_suggestions(&self) -> Result<Option<GenreSuggestions>, LibraryError> {
        Ok(self.genres.borrow().clone())
    }

    fn keep_genre_suggestions(
        &mut self,
        suggestions: &GenreSuggestions,
    ) -> Result<(), LibraryError> {
        self.genres.replace(Some(suggestions.clone()));
        Ok(())
    }

    fn mixes(&self) -> Result<Vec<KeptMix>, LibraryError> {
        Ok(self.mixes.borrow().clone())
    }

    fn keep_mixes(&mut self, mixes: &[KeptMix]) -> Result<(), LibraryError> {
        self.mixes.replace(mixes.to_vec());
        Ok(())
    }
}
