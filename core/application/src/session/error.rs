use orpheus_domain::{HistoryError, LibraryError};
use thiserror::Error;

use crate::edit_playlists::EditPlaylistsError;
use crate::play_queue::PlayQueueError;
use crate::play_track::PlayTrackError;

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("there is no such result")]
    UnknownResult,
    #[error("this track is not there anymore")]
    UnknownTrack,
    #[error("this mix is not offered anymore")]
    UnknownMix,
    #[error("this mix has nothing to play")]
    EmptyMix,
    #[error(transparent)]
    History(#[from] HistoryError),
    #[error(transparent)]
    Library(#[from] LibraryError),
    #[error(transparent)]
    EditPlaylists(#[from] EditPlaylistsError),
    #[error(transparent)]
    PlayTrack(#[from] PlayTrackError),
    #[error(transparent)]
    PlayQueue(#[from] PlayQueueError),
}
