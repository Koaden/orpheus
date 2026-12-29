use crate::errors::HistoryError;
use crate::models::{Listen, Track};

/// What was listened to, kept between launches.
pub trait ListeningHistory {
    /// Adds a listen that is over. It replaces the one held.
    fn record(&mut self, listen: &Listen) -> Result<(), HistoryError>;

    /// Keeps the listen under way, so that it is recorded even if the app is killed.
    fn hold(&mut self, listen: &Listen) -> Result<(), HistoryError>;

    /// The tracks listened to, most recent first, each once.
    fn recent_tracks(&self, limit: usize) -> Result<Vec<Track>, HistoryError>;
}
