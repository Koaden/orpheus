use std::time::{Duration, SystemTime, UNIX_EPOCH};

use orpheus_domain::{
    AlbumSuggestions, ArtistId, GenrePlaylist, GenreSuggestions, KeptMix, LibraryError, MixSubject,
    SuggestionCache, Track,
};
use serde::{Deserialize, Serialize};

use super::collection::StoredAlbum;
use super::{SqliteLibrary, StoredTrack, readable, unkept};

const ALBUMS: &str = "suggested_albums";
const MIXES: &str = "mixes";
const GENRES: &str = "suggested_genres";

#[derive(Serialize, Deserialize)]
struct StoredSuggestions {
    artists: Vec<String>,
    made_at: u64,
    albums: Vec<StoredAlbum>,
}

#[derive(Serialize, Deserialize)]
struct StoredGenres {
    artists: Vec<String>,
    made_at: u64,
    genres: Vec<StoredGenre>,
}

#[derive(Serialize, Deserialize)]
struct StoredGenre {
    id: String,
    title: String,
    artists: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct StoredMix {
    subject: String,
    seed_cover: Option<String>,
    made_at: u64,
    tracks: Vec<StoredTrack>,
}

fn seconds(time: SystemTime) -> u64 {
    let since = time.duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

fn time(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

impl SuggestionCache for SqliteLibrary {
    fn album_suggestions(&self) -> Result<Option<AlbumSuggestions>, LibraryError> {
        let stored = self.setting(ALBUMS)?.and_then(|value| {
            let parsed = serde_json::from_str::<StoredSuggestions>(&value);
            readable("album suggestions", parsed)
        });
        Ok(stored.map(|stored| AlbumSuggestions {
            artists: stored
                .artists
                .into_iter()
                .filter_map(ArtistId::new)
                .collect(),
            made_at: time(stored.made_at),
            albums: stored
                .albums
                .into_iter()
                .filter_map(StoredAlbum::into_album)
                .collect(),
        }))
    }

    fn keep_album_suggestions(
        &mut self,
        suggestions: &AlbumSuggestions,
    ) -> Result<(), LibraryError> {
        let stored = StoredSuggestions {
            artists: suggestions
                .artists
                .iter()
                .map(ToString::to_string)
                .collect(),
            made_at: seconds(suggestions.made_at),
            albums: suggestions.albums.iter().map(StoredAlbum::from).collect(),
        };
        let value = serde_json::to_string(&stored).map_err(unkept)?;
        self.keep_setting(ALBUMS, &value)
    }

    fn genre_suggestions(&self) -> Result<Option<GenreSuggestions>, LibraryError> {
        let stored = self.setting(GENRES)?.and_then(|value| {
            let parsed = serde_json::from_str::<StoredGenres>(&value);
            readable("genre suggestions", parsed)
        });
        Ok(stored.map(|stored| GenreSuggestions {
            artists: stored.artists,
            made_at: time(stored.made_at),
            genres: stored
                .genres
                .into_iter()
                .map(|genre| GenrePlaylist {
                    id: genre.id,
                    title: genre.title,
                    artists: genre.artists,
                })
                .collect(),
        }))
    }

    fn keep_genre_suggestions(
        &mut self,
        suggestions: &GenreSuggestions,
    ) -> Result<(), LibraryError> {
        let stored = StoredGenres {
            artists: suggestions.artists.clone(),
            made_at: seconds(suggestions.made_at),
            genres: suggestions
                .genres
                .iter()
                .map(|genre| StoredGenre {
                    id: genre.id.clone(),
                    title: genre.title.clone(),
                    artists: genre.artists.clone(),
                })
                .collect(),
        };
        let value = serde_json::to_string(&stored).map_err(unkept)?;
        self.keep_setting(GENRES, &value)
    }

    fn mixes(&self) -> Result<Vec<KeptMix>, LibraryError> {
        let stored = self
            .setting(MIXES)?
            .and_then(|value| readable("mixes", serde_json::from_str::<Vec<StoredMix>>(&value)));
        Ok(stored
            .unwrap_or_default()
            .into_iter()
            .map(|mix| KeptMix {
                subject: MixSubject::from_key(&mix.subject),
                seed_cover: mix.seed_cover,
                made_at: time(mix.made_at),
                tracks: mix.tracks.into_iter().map(Track::from).collect(),
            })
            .collect())
    }

    fn keep_mixes(&mut self, mixes: &[KeptMix]) -> Result<(), LibraryError> {
        let stored: Vec<_> = mixes
            .iter()
            .map(|mix| StoredMix {
                subject: mix.subject.key(),
                seed_cover: mix.seed_cover.clone(),
                made_at: seconds(mix.made_at),
                tracks: mix.tracks.iter().map(StoredTrack::from).collect(),
            })
            .collect();
        let value = serde_json::to_string(&stored).map_err(unkept)?;
        self.keep_setting(MIXES, &value)
    }
}
