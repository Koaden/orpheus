//! Business model and ports. No IO.

mod errors;
mod models;
mod ports;

pub use errors::{CatalogError, PlayerError, QueueError, ResolveError};
pub use models::{
    AfterFailure, EndOfQueue, FailureStreak, PlayQueue, Source, StreamUrl, Track, TrackId, Volume,
};
pub use ports::{
    AudioPlayer, PlayerStatus, Randomness, StreamNeed, StreamResolver, TrackCatalog, VolumeControl,
};
