//! Makes the mixes and albums offered, asking the catalog only when what is kept
//! will not do.

use std::collections::HashSet;
use std::time::SystemTime;

use orpheus_domain::{
    ALBUM_ARTISTS, Album, AlbumId, AlbumSuggestions, ArtistHabit, ArtistId, CatalogError,
    CollectionLibrary, Discography, GENRE_ARTISTS, GENRE_MIX_SIZE, GenreGuide, GenreSuggestions,
    Heard, KeptMix, LibraryError, ListeningHistory, MIXES, MixOffer, MixSubject, PlayLog, Played,
    PlaylistId, PlaylistLibrary, SuggestionCache, Taste, Track, TrackCatalog, habits, pick_albums,
    pick_genres,
};

use crate::radio::TASTE_WINDOW;

/// The albums kept, and what to run when they are out of date.
pub struct AlbumShelf<C> {
    pub albums: Vec<Album>,
    pub refresh: Option<AlbumRefresh<C>>,
}

/// Loads the artists' pages, on its own so that nothing waits for it.
pub struct AlbumRefresh<C> {
    catalog: C,
    artists: Vec<ArtistId>,
    known: HashSet<AlbumId>,
    now: SystemTime,
}

impl<C: Discography> AlbumRefresh<C> {
    /// None when no page could be had, for what is kept to stay.
    pub fn run(self) -> Option<AlbumSuggestions> {
        let pages: Vec<Vec<Album>> = self
            .artists
            .iter()
            .filter_map(|artist| match self.catalog.artist(artist) {
                Ok(page) => Some(page.albums),
                Err(error) => {
                    log::warn!("artist page not loaded: {error}");
                    None
                }
            })
            .collect();
        (!pages.is_empty()).then(|| AlbumSuggestions {
            albums: pick_albums(pages, &self.known),
            artists: self.artists,
            made_at: self.now,
        })
    }
}

/// The mixes offered, and what to run when those of the genres are out of date.
pub struct MixShelf<C> {
    pub mixes: Vec<MixOffer>,
    pub refresh: Option<GenreRefresh<C>>,
}

/// Looks through the genres, on its own so that nothing waits for it.
pub struct GenreRefresh<C> {
    catalog: C,
    habits: Vec<ArtistHabit>,
    now: SystemTime,
}

impl<C: GenreGuide> GenreRefresh<C> {
    /// None when the genres could not be had, for what is kept to stay.
    pub fn run(self) -> Option<GenreSuggestions> {
        let artists = names(&self.habits);
        match self.catalog.genre_playlists(&artists) {
            Ok(found) => Some(GenreSuggestions {
                genres: pick_genres(found, &self.habits),
                artists,
                made_at: self.now,
            }),
            Err(error) => {
                log::warn!("genres not loaded: {error}");
                None
            }
        }
    }
}

fn names(habits: &[ArtistHabit]) -> Vec<String> {
    habits.iter().map(|habit| habit.name.clone()).collect()
}

/// How many of the first artists listened to make the genres be asked again.
const GENRES_FOLLOW: usize = 5;

/// The tracks of a mix, at hand or still to ask for.
pub enum MixRequest<C> {
    Kept(KeptMix),
    Load(MixLoad<C>),
}

pub struct MixLoad<C> {
    catalog: C,
    subject: MixSubject,
    cover: Option<String>,
    source: MixSource,
    now: SystemTime,
}

/// Where the tracks of a mix come from.
enum MixSource {
    Radio(Box<Track>),
    Playlist(String),
}

impl<C: TrackCatalog + GenreGuide> MixRequest<C> {
    pub fn run(self) -> Result<KeptMix, CatalogError> {
        match self {
            Self::Kept(mix) => Ok(mix),
            Self::Load(load) => Ok(KeptMix {
                tracks: match load.source {
                    MixSource::Radio(seed) => load.catalog.radio(&seed)?,
                    MixSource::Playlist(id) => load.catalog.genre_tracks(&id)?,
                },
                seed_cover: load.cover,
                subject: load.subject,
                made_at: load.now,
            }),
        }
    }
}

pub(crate) struct Suggest<C, L> {
    catalog: C,
    library: L,
    /// Whether the albums are being asked for already.
    refreshing: bool,
    /// The same for the genres.
    refreshing_genres: bool,
}

impl<C, L> Suggest<C, L>
where
    C: TrackCatalog + Discography + GenreGuide + Clone,
    L: ListeningHistory + PlaylistLibrary + PlayLog + CollectionLibrary + SuggestionCache,
{
    pub(crate) fn new(catalog: C, library: L) -> Self {
        Self {
            catalog,
            library,
            refreshing: false,
            refreshing_genres: false,
        }
    }

    /// The mixes of the artists, told from the history alone, then those of the
    /// genres as they were last found.
    pub(crate) fn mixes(&mut self, now: SystemTime) -> Result<MixShelf<C>, LibraryError> {
        let habits = self.habits()?;
        let followed: Vec<ArtistHabit> = habits.iter().take(GENRE_ARTISTS).cloned().collect();
        let artists = names(&followed);
        let mut shelf = MixShelf {
            mixes: habits.into_iter().take(MIXES).map(MixOffer::from).collect(),
            refresh: None,
        };
        if artists.is_empty() {
            return Ok(shelf);
        }
        let leading = &artists[..artists.len().min(GENRES_FOLLOW)];
        let kept = self.library.genre_suggestions()?;
        let stale = kept.as_ref().is_none_or(|kept| {
            let followed = &kept.artists[..kept.artists.len().min(GENRES_FOLLOW)];
            let asked = GenreSuggestions {
                artists: followed.to_vec(),
                made_at: kept.made_at,
                genres: Vec::new(),
            };
            asked.is_stale(leading, now)
        });
        let genres = kept.map_or_default(|kept| kept.genres);
        shelf.mixes.extend(genres.iter().map(MixOffer::from));
        if stale && !self.refreshing_genres {
            self.refreshing_genres = true;
            shelf.refresh = Some(GenreRefresh {
                catalog: self.catalog.clone(),
                habits: followed,
                now,
            });
        }
        Ok(shelf)
    }

    /// To call once a refresh ran, whatever it found.
    pub(crate) fn keep_genres(
        &mut self,
        found: Option<GenreSuggestions>,
    ) -> Result<(), LibraryError> {
        self.refreshing_genres = false;
        found.map_or(Ok(()), |found| self.library.keep_genre_suggestions(&found))
    }

    /// None for a subject no mix is offered for.
    pub(crate) fn mix(
        &self,
        subject: &MixSubject,
        now: SystemTime,
    ) -> Result<Option<MixRequest<C>>, LibraryError> {
        let kept = self.library.mixes()?.into_iter();
        let mut kept = kept.filter(|mix| mix.subject == *subject && mix.is_fresh(now));
        if let Some(mix) = kept.next() {
            return Ok(Some(MixRequest::Kept(mix)));
        }
        let found = match subject {
            MixSubject::Artist(name) => {
                let habits = self.habits()?.into_iter().take(MIXES);
                let habit = habits.into_iter().find(|habit| habit.name == *name);
                habit.map(|habit| {
                    let cover = habit.favourite.cover.clone();
                    (cover, MixSource::Radio(Box::new(habit.favourite)))
                })
            }
            MixSubject::Genre(title) => {
                let kept = self.library.genre_suggestions()?;
                let genres = kept.map_or_default(|kept| kept.genres).into_iter();
                let genre = genres.into_iter().find(|genre| genre.title == *title);
                genre.map(|genre| (None, MixSource::Playlist(genre.id)))
            }
        };
        Ok(found.map(|(cover, source)| {
            MixRequest::Load(MixLoad {
                catalog: self.catalog.clone(),
                subject: subject.clone(),
                cover,
                source,
                now,
            })
        }))
    }

    /// The tracks of a mix as they are to be played. It is kept as the catalog gave
    /// it, for the tastes to be applied as they are by then.
    pub(crate) fn open_mix(
        &mut self,
        mix: KeptMix,
        now: SystemTime,
    ) -> Result<Vec<Track>, LibraryError> {
        let mut tracks = mix.tracks.clone();
        if !tracks.is_empty() {
            let mut kept = self.library.mixes()?;
            kept.retain(|other| other.subject != mix.subject && other.is_fresh(now));
            kept.push(mix);
            self.library.keep_mixes(&kept)?;
        }
        let (liked, listens) = self.listened()?;
        let taste = Taste::new(&liked, &listens);
        tracks.retain(|track| !taste.rejected().contains(track.id()));
        taste.prefer(&mut tracks);
        tracks.truncate(GENRE_MIX_SIZE);
        Ok(tracks)
    }

    pub(crate) fn albums(&mut self, now: SystemTime) -> Result<AlbumShelf<C>, LibraryError> {
        let artists: Vec<ArtistId> = self
            .habits()?
            .into_iter()
            .filter_map(|habit| habit.artist_id)
            .take(ALBUM_ARTISTS)
            .collect();
        let mut shelf = AlbumShelf {
            albums: Vec::new(),
            refresh: None,
        };
        if artists.is_empty() {
            return Ok(shelf);
        }
        let known = self.known_albums()?;
        let kept = self.library.album_suggestions()?;
        let stale = kept
            .as_ref()
            .is_none_or(|kept| kept.is_stale(&artists, now));
        shelf.albums = kept.map_or_default(|kept| kept.albums);
        shelf.albums.retain(|album| !known.contains(&album.id));
        if stale && !self.refreshing {
            self.refreshing = true;
            shelf.refresh = Some(AlbumRefresh {
                catalog: self.catalog.clone(),
                artists,
                known,
                now,
            });
        }
        Ok(shelf)
    }

    /// To call once a refresh ran, whatever it found.
    pub(crate) fn keep_albums(
        &mut self,
        found: Option<AlbumSuggestions>,
    ) -> Result<(), LibraryError> {
        self.refreshing = false;
        found.map_or(Ok(()), |found| self.library.keep_album_suggestions(&found))
    }

    /// Those played or saved.
    fn known_albums(&self) -> Result<HashSet<AlbumId>, LibraryError> {
        let played = self.library.played()?.into_iter();
        let played = played.filter_map(|played| match played {
            Played::Album(album) => Some(album.id),
            Played::Playlist(_) => None,
        });
        let saved = self.library.saved_albums()?.into_iter();
        Ok(played.chain(saved.map(|album| album.id)).collect())
    }

    fn habits(&self) -> Result<Vec<ArtistHabit>, LibraryError> {
        let (liked, listens) = self.listened()?;
        Ok(habits(&liked, &listens))
    }

    fn listened(&self) -> Result<(Vec<Track>, Vec<Heard>), LibraryError> {
        let liked = self.library.playlist_tracks(&PlaylistId::liked())?;
        let listens = self.library.listens(TASTE_WINDOW);
        let listens = listens.map_err(|error| LibraryError(error.0))?;
        Ok((liked, listens))
    }
}
