//! One file of in-memory fakes per group of ports.

pub use catalog::FixedCatalog;
pub use downloads::{MemoryDownloads, RecordingFiles};
pub use library::MemoryLibrary;
pub use lyrics::FixedLyrics;
pub use player::{RecordingPlayer, UrlFromId};
pub use player_control::AskedPlayer;
pub use sync::{MemoryEvents, ScriptedNetwork, device, event, hello, paired};

mod catalog;
mod downloads;
mod library;
mod lyrics;
mod player;
mod player_control;
mod sync;

use std::marker::PhantomData;

use orpheus_application::{PlayQueueError, Ports, Session, SessionError};
use orpheus_domain::{Discography, GenreGuide, StreamResolver, Track, TrackCatalog};
use orpheus_tests::AlwaysFirst;

/// The session on fakes, whose catalog or resolver a test can swap.
pub struct Fakes<C = FixedCatalog, R = UrlFromId>(PhantomData<(C, R)>);

impl<C, R> Ports for Fakes<C, R>
where
    C: TrackCatalog + Discography + GenreGuide + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
{
    type Catalog = C;
    type Resolver = R;
    type Player = RecordingPlayer;
    type Randomness = AlwaysFirst;
    type Library = MemoryLibrary;
}

pub type Listener = Session<Fakes>;

pub fn open_session<C, R>(
    catalog: C,
    resolver: R,
    player: &RecordingPlayer,
    library: MemoryLibrary,
) -> Session<Fakes<C, R>>
where
    C: TrackCatalog + Discography + GenreGuide + Clone + Send + 'static,
    R: StreamResolver + Send + Sync + 'static,
{
    Session::new(catalog, resolver, player.clone(), AlwaysFirst, library)
}

/// A session whose search has found these tracks, with an empty radio.
pub fn searched(found: Vec<Track>, player: &RecordingPlayer) -> Result<Listener, SessionError> {
    with_radio(found, Vec::new(), player)
}

pub fn with_radio(
    found: Vec<Track>,
    radio: Vec<Track>,
    player: &RecordingPlayer,
) -> Result<Listener, SessionError> {
    let catalog = FixedCatalog {
        found,
        radio,
        ..FixedCatalog::default()
    };
    let history = MemoryLibrary::default();
    let mut session = open_session(catalog, UrlFromId, player, history);
    session.search("query").map_err(PlayQueueError::from)?;
    Ok(session)
}
