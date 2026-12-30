use crate::models::{Album, Artist, Track};

/// What was opened from the results of a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchPick {
    /// Each kept whole: it can be shown without the network.
    Track(Track),
    Artist(Artist),
    Album(Album),
}
