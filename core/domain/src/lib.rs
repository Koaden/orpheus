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
    Listen, LyricLine, Lyrics, LyricsCandidate, PlainLyrics, Playlist, PlaylistArt, PlaylistId,
    PlaylistName, PlaylistPicture, Queue, Repeat, ResumePoint, SearchResults, SongName, Source,
    StreamUrl, SyncedLyrics, Track, TrackId, Version, Volume, is_on_device,
};
pub use ports::{
    AudioPlayer, CollectionLibrary, Discography, DownloadLibrary, ListeningHistory, LyricsLibrary,
    LyricsSource, PlayerStatus, PlaylistLibrary, Randomness, ResumeMemory, StreamNeed,
    StreamResolver, TrackCatalog, TrackFiles, VolumeControl, VolumeMemory,
};
