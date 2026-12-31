//! Business model and ports. No IO.

mod errors;
mod models;
mod ports;

pub use errors::{
    CatalogError, DownloadError, HistoryError, LibraryError, LyricsError, PlayerError,
    PlaylistError, QueueError, ResolveError,
};
pub use models::{
    AfterFailure, Album, AlbumId, AlbumPage, Artist, ArtistId, ArtistPage, Credit, FailureStreak,
    Heard, Listen, LyricLine, Lyrics, LyricsCandidate, PlainLyrics, Played, Playlist, PlaylistArt,
    PlaylistId, PlaylistName, PlaylistPicture, Queue, QueueSnapshot, RadioNeed, Repeat,
    ResumePoint, SearchPick, SearchResults, Seeds, SongName, Source, StreamUrl, SyncedLyrics,
    Taste, Track, TrackId, Version, Volume, blend, is_on_device, pick_downloaded,
};
pub use ports::{
    AudioPlayer, CollectionLibrary, Discography, DownloadLibrary, ListeningHistory, LyricsLibrary,
    LyricsSource, PlayLog, PlayerStatus, PlaylistLibrary, Randomness, ResumeMemory, SearchLog,
    StreamNeed, StreamResolver, TrackCatalog, TrackFiles, VolumeControl, VolumeMemory,
};
