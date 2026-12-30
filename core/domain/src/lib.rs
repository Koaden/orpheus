//! Business model and ports. No IO.

mod errors;
mod models;
mod ports;

pub use errors::{
    CatalogError, DownloadError, HistoryError, LibraryError, PlayerError, PlaylistError,
    QueueError, ResolveError,
};
pub use models::{
    AfterFailure, FailureStreak, Listen, Playlist, PlaylistId, PlaylistName, Queue, Repeat, Source,
    StreamUrl, Track, TrackId, Volume,
};
pub use ports::{
    AudioPlayer, DownloadLibrary, ListeningHistory, PlayerStatus, PlaylistLibrary, Randomness,
    StreamNeed, StreamResolver, TrackCatalog, TrackFiles, VolumeControl, VolumeMemory,
};
