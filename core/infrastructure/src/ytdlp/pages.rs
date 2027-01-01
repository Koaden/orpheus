//! The worker's answers about what the catalog shows: searches, artists and albums.

use orpheus_domain::{
    Album, AlbumId, AlbumPage, Artist, ArtistId, ArtistPage, CatalogError, GenrePlaylist,
    SearchResults,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::{Entry, to_track};

#[derive(Deserialize)]
struct Search {
    #[serde(default)]
    entries: Vec<Entry>,
    #[serde(default)]
    artists: Vec<ArtistEntry>,
    #[serde(default)]
    albums: Vec<AlbumEntry>,
}

#[derive(Deserialize)]
struct ArtistEntry {
    id: String,
    name: String,
    cover: Option<String>,
}

#[derive(Deserialize)]
struct AlbumEntry {
    id: String,
    title: String,
    #[serde(default)]
    artist: String,
    kind: String,
    year: Option<String>,
    cover: Option<String>,
}

#[derive(Deserialize)]
struct ArtistAnswer {
    name: String,
    cover: Option<String>,
    album_count: Option<u32>,
    #[serde(default)]
    entries: Vec<Entry>,
    #[serde(default)]
    albums: Vec<AlbumEntry>,
}

#[derive(Deserialize)]
struct AlbumAnswer {
    #[serde(flatten)]
    album: AlbumHead,
    artist_id: Option<String>,
    #[serde(default)]
    entries: Vec<Entry>,
}

/// An album's own page does not repeat its identifier.
#[derive(Deserialize)]
struct AlbumHead {
    title: String,
    #[serde(default)]
    artist: String,
    kind: String,
    year: Option<String>,
    cover: Option<String>,
}

/// An entry without an identifier could not be opened, and is left out.
fn to_artist(entry: ArtistEntry) -> Option<Artist> {
    Some(Artist {
        id: ArtistId::new(entry.id)?,
        name: entry.name,
        cover: entry.cover,
    })
}

fn to_album(entry: AlbumEntry) -> Option<Album> {
    Some(Album {
        id: AlbumId::new(entry.id)?,
        title: entry.title,
        artist: entry.artist,
        kind: entry.kind,
        year: entry.year,
        cover: entry.cover,
    })
}

fn parse<T: DeserializeOwned>(answer: Value) -> Result<T, CatalogError> {
    serde_json::from_value(answer)
        .map_err(|error| CatalogError::Unavailable(format!("unexpected yt-dlp answer: {error}")))
}

pub fn parse_search(answer: Value) -> Result<SearchResults, CatalogError> {
    let search: Search = parse(answer)?;
    Ok(SearchResults {
        tracks: search.entries.into_iter().filter_map(to_track).collect(),
        artists: search.artists.into_iter().filter_map(to_artist).collect(),
        albums: search.albums.into_iter().filter_map(to_album).collect(),
    })
}

pub fn parse_artist(id: &ArtistId, answer: Value) -> Result<ArtistPage, CatalogError> {
    if answer["found"] == false {
        return Err(CatalogError::NoArtistPage);
    }
    let page: ArtistAnswer = parse(answer)?;
    Ok(ArtistPage {
        artist: Artist {
            id: id.clone(),
            name: page.name,
            cover: page.cover,
        },
        album_count: page.album_count,
        tracks: page.entries.into_iter().filter_map(to_track).collect(),
        albums: page.albums.into_iter().filter_map(to_album).collect(),
    })
}

pub fn parse_album(id: &AlbumId, answer: Value) -> Result<AlbumPage, CatalogError> {
    let page: AlbumAnswer = parse(answer)?;
    let head = page.album;
    Ok(AlbumPage {
        album: Album {
            id: id.clone(),
            title: head.title,
            artist: head.artist,
            kind: head.kind,
            year: head.year,
            cover: head.cover,
        },
        artist_id: page.artist_id.and_then(ArtistId::new),
        tracks: page.entries.into_iter().filter_map(to_track).collect(),
    })
}

#[derive(Deserialize)]
struct Genres {
    playlists: Vec<Genre>,
}

#[derive(Deserialize)]
struct Genre {
    id: String,
    title: String,
    artists: Vec<String>,
}

pub fn parse_genres(answer: Value) -> Result<Vec<GenrePlaylist>, CatalogError> {
    let genres: Genres = serde_json::from_value(answer)
        .map_err(|error| CatalogError::Unavailable(format!("unexpected yt-dlp answer: {error}")))?;
    Ok(genres
        .playlists
        .into_iter()
        .map(|genre| GenrePlaylist {
            id: genre.id,
            title: genre.title,
            artists: genre.artists,
        })
        .collect())
}
