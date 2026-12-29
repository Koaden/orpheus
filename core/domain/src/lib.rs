//! Business model and ports. No IO.

mod errors;
mod models;
mod ports;

pub use errors::{
    CatalogError, DownloadError, HistoryError, LibraryError, PlayerError, PlaylistError,
    QueueError, ResolveError,
};
pub use models::{
    AfterFailure, Album, AlbumId, AlbumPage, Artist, ArtistId, ArtistPage, Credit, FailureStreak,
    Listen, Playlist, PlaylistArt, PlaylistId, PlaylistName, PlaylistPicture, Queue, Repeat,
    ResumePoint, SearchResults, Source, StreamUrl, Track, TrackId, Volume, is_on_device,
};
pub use ports::{
    AudioPlayer, CollectionLibrary, Discography, DownloadLibrary, ListeningHistory, PlayerStatus,
    PlaylistLibrary, Randomness, ResumeMemory, StreamNeed, StreamResolver, TrackCatalog,
    TrackFiles, VolumeControl, VolumeMemory,
};
