use crate::models::{Album, PlaylistId};

/// A list of tracks that was started as such.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Played {
    Playlist(PlaylistId),
    /// Kept whole: it can be shown without being saved, or the network.
    Album(Album),
}
