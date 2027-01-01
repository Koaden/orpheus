use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, io};

use orpheus_domain::{
    AlbumId, AlbumPage, ArtistId, ArtistPage, CatalogError, Credit, Discography, DownloadError,
    GenreGuide, GenrePlaylist, ResolveError, SearchResults, Source, StreamNeed, StreamResolver,
    StreamUrl, Track, TrackCatalog, TrackFiles,
};
use serde::Deserialize;
use serde_json::{Value, json};

mod lrclib;
mod pages;
mod process;
mod youtube_lyrics;

pub use lrclib::LrclibLyricsSource;
pub use pages::{parse_album, parse_artist, parse_genres, parse_search};
pub use process::{Workers, read_answer};
pub use youtube_lyrics::YouTubeLyricsSource;

/// Carries a request to `worker.py` and brings back its answer.
pub trait YtDlpBridge {
    fn ask(&self, request: &Value) -> Result<Value, String>;
}

impl YtDlpBridge for Workers {
    fn ask(&self, request: &Value) -> Result<Value, String> {
        Workers::ask(self, request)
    }
}

const SEARCH_RESULTS: usize = 10;
const RADIO_SIZE: usize = 25;
/// Larger, as the album's own tracks are in it and already queued.
const ALBUM_RADIO_SIZE: usize = 50;
/// One for the listener, three for the radio and four for the tracks resolved ahead.
const WARM_WORKERS: usize = 8;

#[derive(Clone)]
pub struct YtDlp<B = Workers> {
    bridge: B,
}

impl YtDlp {
    /// Loads yt-dlp now, so that the first request does not pay for it.
    pub fn start() -> io::Result<Self> {
        let workers = Workers::start(WARM_WORKERS)?;
        Ok(Self::with_bridge(workers))
    }
}

impl<B: YtDlpBridge> YtDlp<B> {
    pub fn with_bridge(bridge: B) -> Self {
        Self { bridge }
    }

    /// Downloads of this yt-dlp, kept in one folder.
    pub fn downloading_into(self, folder: PathBuf) -> DownloadFolder<B> {
        DownloadFolder {
            ytdlp: self,
            folder,
        }
    }

    /// The lyrics asked through this yt-dlp's process.
    pub fn lyrics_source(&self) -> LrclibLyricsSource<B>
    where
        B: Clone,
    {
        LrclibLyricsSource::new(self.bridge.clone())
    }

    /// The lyrics `YouTube` Music attaches to a video, asked through the same process.
    pub fn video_lyrics_source(&self) -> YouTubeLyricsSource<B>
    where
        B: Clone,
    {
        YouTubeLyricsSource::new(self.bridge.clone())
    }

    fn catalog(&self, request: Value) -> Result<Value, CatalogError> {
        self.bridge.ask(&request).map_err(CatalogError::Unavailable)
    }
}

impl<B: YtDlpBridge> TrackCatalog for YtDlp<B> {
    fn search(&self, query: &str) -> Result<SearchResults, CatalogError> {
        let request = json!({"op": "search", "query": query, "limit": SEARCH_RESULTS});
        parse_search(self.catalog(request)?)
    }

    fn radio(&self, seed: &Track) -> Result<Vec<Track>, CatalogError> {
        let Source::YouTube { video_id } = seed.source();
        let request = json!({"op": "radio", "video_id": video_id, "limit": RADIO_SIZE});
        parse_tracks(self.catalog(request)?)
    }

    fn album_radio(&self, album: &AlbumId) -> Result<Vec<Track>, CatalogError> {
        let request =
            json!({"op": "album_radio", "album_id": album.to_string(), "limit": ALBUM_RADIO_SIZE});
        parse_tracks(self.catalog(request)?)
    }
}

impl<B: YtDlpBridge> GenreGuide for YtDlp<B> {
    fn genre_playlists(&self, artists: &[String]) -> Result<Vec<GenrePlaylist>, CatalogError> {
        let request = json!({"op": "genre_playlists", "artists": artists});
        parse_genres(self.catalog(request)?)
    }

    fn genre_tracks(&self, playlist: &str) -> Result<Vec<Track>, CatalogError> {
        let request = json!({"op": "genre_tracks", "playlist_id": playlist});
        parse_tracks(self.catalog(request)?)
    }
}

impl<B: YtDlpBridge> Discography for YtDlp<B> {
    fn artist(&self, id: &ArtistId) -> Result<ArtistPage, CatalogError> {
        let request = json!({"op": "artist", "artist_id": id.to_string()});
        parse_artist(id, self.catalog(request)?)
    }

    fn has_artist_page(&self, id: &ArtistId) -> Result<bool, CatalogError> {
        let request = json!({"op": "artist_page", "artist_id": id.to_string()});
        let answer = self.catalog(request)?;
        match answer["found"].as_bool() {
            Some(found) => Ok(found),
            None => Err(CatalogError::Unavailable("unexpected yt-dlp answer".into())),
        }
    }

    fn album(&self, id: &AlbumId) -> Result<AlbumPage, CatalogError> {
        let request = json!({"op": "album", "album_id": id.to_string()});
        parse_album(id, self.catalog(request)?)
    }
}

impl<B: YtDlpBridge> StreamResolver for YtDlp<B> {
    fn resolve(&self, track: &Track, need: StreamNeed) -> Result<StreamUrl, ResolveError> {
        let Source::YouTube { video_id } = track.source();
        let reliable = need == StreamNeed::Reliable;
        let request = json!({"op": "resolve", "video_id": video_id, "reliable": reliable});
        let answer = self.bridge.ask(&request).map_err(ResolveError)?;
        match answer["url"].as_str() {
            Some(url) => Ok(StreamUrl(url.to_owned())),
            None => Err(ResolveError("yt-dlp returned no URL".into())),
        }
    }
}

#[derive(Clone)]
pub struct DownloadFolder<B = Workers> {
    ytdlp: YtDlp<B>,
    folder: PathBuf,
}

impl<B: YtDlpBridge> TrackFiles for DownloadFolder<B> {
    fn fetch(&self, track: &Track) -> Result<PathBuf, DownloadError> {
        let Source::YouTube { video_id } = track.source();
        let folder = self.folder.to_string_lossy();
        let request = json!({"op": "download", "video_id": video_id, "folder": folder});
        let answer = self.ytdlp.bridge.ask(&request).map_err(DownloadError)?;
        match answer["file"].as_str() {
            Some(file) => Ok(PathBuf::from(file)),
            None => Err(DownloadError("yt-dlp returned no file".into())),
        }
    }

    fn size(&self, file: &Path) -> Result<u64, DownloadError> {
        match fs::metadata(file) {
            Ok(metadata) => Ok(metadata.len()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0),
            Err(error) => Err(DownloadError(error.to_string())),
        }
    }

    fn delete(&self, file: &Path) -> Result<(), DownloadError> {
        match fs::remove_file(file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                Err(DownloadError(error.to_string()))
            }
            _ => Ok(()),
        }
    }
}

#[derive(Deserialize)]
struct Playlist {
    /// Empty when `YouTube` has no mix for a video.
    #[serde(default)]
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    title: Option<String>,
    channel: Option<String>,
    uploader: Option<String>,
    duration: Option<f64>,
    cover: Option<String>,
    artist_id: Option<String>,
    #[serde(default)]
    credits: Vec<CreditEntry>,
    album: Option<String>,
}

#[derive(Deserialize)]
struct CreditEntry {
    name: String,
    artist_id: Option<String>,
}

pub fn parse_tracks(answer: Value) -> Result<Vec<Track>, CatalogError> {
    let playlist: Playlist = serde_json::from_value(answer)
        .map_err(|error| CatalogError::Unavailable(format!("unexpected yt-dlp answer: {error}")))?;
    Ok(playlist.entries.into_iter().filter_map(to_track).collect())
}

/// Removed or private videos come without a title.
fn to_track(entry: Entry) -> Option<Track> {
    let artist = entry.channel.or(entry.uploader).unwrap_or_default();
    let duration = entry
        .duration
        .and_then(|seconds| Duration::try_from_secs_f64(seconds).ok());
    let source = Source::YouTube { video_id: entry.id };
    let cover = entry.cover.unwrap_or_else(|| video_cover(&source));
    let mut track = Track::new(entry.title?, artist, duration, source).with_cover(cover);
    track.artist_id = entry.artist_id.and_then(ArtistId::new);
    track.credits = entry
        .credits
        .into_iter()
        .map(|credit| Credit {
            name: credit.name,
            artist_id: credit.artist_id.and_then(ArtistId::new),
        })
        .collect();
    track.album = entry.album.and_then(AlbumId::new);
    Some(track)
}

/// The frame of the video, whose middle square is the art of a song.
pub(crate) fn video_cover(source: &Source) -> String {
    let Source::YouTube { video_id } = source;
    format!("https://i.ytimg.com/vi/{video_id}/mqdefault.jpg")
}
