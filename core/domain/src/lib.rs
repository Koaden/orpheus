//! Business model and ports. No IO.

mod errors;
mod models;
mod ports;

pub use errors::{CatalogError, HistoryError, LibraryError, PlayerError, QueueError, ResolveError};
pub use models::{
    AfterFailure, FailureStreak, Listen, Queue, Repeat, Source, StreamUrl, Track, TrackId, Volume,
};
pub use ports::{
    AudioPlayer, ListeningHistory, PlayerStatus, Randomness, StreamNeed, StreamResolver,
    TrackCatalog, VolumeControl, VolumeMemory,
};
