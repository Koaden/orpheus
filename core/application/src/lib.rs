//! Use cases, built on the domain ports.

mod browsing;
mod download_tracks;
mod edit_collection;
mod edit_playlists;
mod fallback_lyrics;
mod followed_lyrics;
mod keep_resume_point;
mod local_first;
mod log_listens;
mod on_device;
mod play_queue;
mod play_track;
mod problem;
mod radio;
mod read_lyrics;
mod search_tracks;
mod session;
mod stream_cache;
mod suggest;

pub use browsing::Browsing;
pub use download_tracks::{DownloadTracks, DownloadTracksError};
pub use edit_collection::EditCollection;
pub use edit_playlists::{EditPlaylists, EditPlaylistsError, ListedPlaylist};
pub use fallback_lyrics::FallbackLyrics;
pub use followed_lyrics::FollowedLyrics;
pub use local_first::LocalFirst;
pub use log_listens::LogListens;
pub use on_device::OnDevice;
pub use play_queue::PlayQueueError;
pub use play_track::{PlayTrack, PlayTrackError};
pub use problem::Problem;
pub use read_lyrics::ReadLyrics;
pub use search_tracks::SearchTracks;
pub use session::{Library, Origin, Ports, RecentCollection, Session, SessionError};
pub use stream_cache::StreamCache;
pub use suggest::{AlbumRefresh, AlbumShelf, GenreRefresh, MixLoad, MixRequest, MixShelf};
