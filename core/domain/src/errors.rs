mod catalog;
mod download;
mod history;
mod library;
mod lyrics;
mod player;
mod playlist;
mod queue;
mod resolve;

pub use catalog::CatalogError;
pub use download::DownloadError;
pub use history::HistoryError;
pub use library::LibraryError;
pub use lyrics::LyricsError;
pub use player::PlayerError;
pub use playlist::PlaylistError;
pub use queue::QueueError;
pub use resolve::ResolveError;
