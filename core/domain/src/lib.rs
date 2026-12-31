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
    Listen, LyricLine, Lyrics, LyricsCandidate, PlainLyrics, Played, Playlist, PlaylistArt,
    PlaylistId, PlaylistName, PlaylistPicture, Queue, QueueSnapshot, Repeat, ResumePoint,
    SearchPick, SearchResults, SongName, Source, StreamUrl, SyncedLyrics, Track, TrackId, Version,
    Volume, is_on_device,
};
pub use ports::{
    AudioPlayer, CollectionLibrary, Discography, DownloadLibrary, ListeningHistory, LyricsLibrary,
    LyricsSource, PlayLog, PlayerStatus, PlaylistLibrary, Randomness, ResumeMemory, SearchLog,
    StreamNeed, StreamResolver, TrackCatalog, TrackFiles, VolumeControl, VolumeMemory,
};
