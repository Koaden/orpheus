//! What is offered on the home screen. Offline, none of it can be had.

use std::time::SystemTime;

use orpheus_domain::{
    AlbumSuggestions, GenreSuggestions, KeptMix, LibraryError, MixLink, MixSubject, Playlist,
    PlaylistId, Track, TrackId,
};

use super::{Origin, Ports, Session, SessionError};
use crate::suggest::{AlbumShelf, MixRequest, MixShelf};

impl<P: Ports> Session<P> {
    /// The mixes to show now. A refresh is to be run without holding the session,
    /// then given to [`Self::keep_genre_suggestions`].
    pub fn suggested_mixes(
        &mut self,
        now: SystemTime,
    ) -> Result<MixShelf<P::Catalog>, LibraryError> {
        if self.play_track().offline() {
            return Ok(MixShelf {
                mixes: Vec::new(),
                refresh: None,
            });
        }
        self.suggest.mixes(now)
    }

    pub fn keep_genre_suggestions(
        &mut self,
        found: Option<GenreSuggestions>,
    ) -> Result<(), LibraryError> {
        self.suggest.keep_genres(found)
    }

    /// The albums to show now. A refresh is to be run without holding the session,
    /// then given to [`Self::keep_album_suggestions`].
    pub fn suggested_albums(
        &mut self,
        now: SystemTime,
    ) -> Result<AlbumShelf<P::Catalog>, LibraryError> {
        if self.play_track().offline() {
            return Ok(AlbumShelf {
                albums: Vec::new(),
                refresh: None,
            });
        }
        self.suggest.albums(now)
    }

    pub fn keep_album_suggestions(
        &mut self,
        found: Option<AlbumSuggestions>,
    ) -> Result<(), LibraryError> {
        self.suggest.keep_albums(found)
    }

    /// The tracks of a mix: run without holding the session, then give them to
    /// [`Self::mix_tracks`] or [`Self::play_mix`].
    pub fn mix(
        &self,
        subject: &MixSubject,
        now: SystemTime,
    ) -> Result<MixRequest<P::Catalog>, SessionError> {
        let mix = self.suggest.mix(subject, now)?;
        mix.ok_or(SessionError::UnknownMix)
    }

    /// A mix as it would be played now. Its tracks count as shown, to be queued or
    /// liked from there.
    pub fn mix_tracks(
        &mut self,
        mix: KeptMix,
        now: SystemTime,
    ) -> Result<Vec<Track>, LibraryError> {
        self.opened = self.suggest.open_mix(mix, now)?;
        self.get_ready(&self.opened);
        Ok(self.opened.clone())
    }

    /// Makes a playlist of a mix, to be kept. A mix already kept answers with its
    /// playlist, whatever it was renamed to since.
    pub fn keep_mix(
        &mut self,
        mix: KeptMix,
        name: &str,
        now: SystemTime,
    ) -> Result<PlaylistId, SessionError> {
        let of_this_mix = |playlist: &Playlist| {
            let link = playlist.mix.as_ref();
            link.is_some_and(|link| link.subject == mix.subject)
        };
        if let Some(kept) = self.playlists.all()?.into_iter().find(of_this_mix) {
            return Ok(kept.id);
        }
        let link = MixLink {
            subject: mix.subject.clone(),
            cover: mix.cover().map(str::to_owned),
        };
        let tracks = self.mix_tracks(mix, now)?;
        if tracks.is_empty() {
            return Err(SessionError::EmptyMix);
        }
        let playlist = self.playlists.create(name)?;
        self.playlists.tie_to_mix(&playlist, &link)?;
        for track in &tracks {
            self.playlists.add(&playlist, track)?;
        }
        Ok(playlist)
    }

    /// Plays a mix, from a track of it when one is chosen. The track is told by its
    /// id: the tastes may have moved it since the mix was shown.
    pub fn play_mix(
        &mut self,
        mix: KeptMix,
        from: Option<&TrackId>,
        now: SystemTime,
    ) -> Result<(), SessionError> {
        let source = Origin::Mix(mix.subject.name().to_owned());
        let tracks = self.mix_tracks(mix, now)?;
        let index = from.and_then(|from| tracks.iter().position(|track| track.id() == from));
        self.play_list(tracks, index, self.shuffle, source)
    }
}
