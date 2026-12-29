//! Use cases, built on the domain ports.

mod download_tracks;
mod edit_collection;
mod edit_playlists;
mod keep_resume_point;
mod local_first;
mod log_listens;
mod play_queue;
mod play_track;
mod search_tracks;
mod session;
mod stream_cache;

pub use download_tracks::{DownloadTracks, DownloadTracksError};
pub use edit_collection::EditCollection;
pub use edit_playlists::{EditPlaylists, EditPlaylistsError};
pub use local_first::LocalFirst;
pub use log_listens::LogListens;
pub use play_queue::PlayQueueError;
pub use play_track::{PlayTrack, PlayTrackError};
pub use search_tracks::SearchTracks;
pub use session::{Origin, Session, SessionError};
pub use stream_cache::StreamCache;
