use crate::errors::LibraryError;
use crate::models::Played;

/// The playlists and albums started, kept between launches.
pub trait PlayLog {
    fn log_played(&mut self, played: &Played) -> Result<(), LibraryError>;

    /// Most recent first, each once.
    fn played(&self) -> Result<Vec<Played>, LibraryError>;
}
