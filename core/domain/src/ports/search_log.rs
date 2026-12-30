use crate::errors::LibraryError;
use crate::models::SearchPick;

/// What was picked from searches, kept between launches.
pub trait SearchLog {
    fn log_picked(&mut self, pick: &SearchPick) -> Result<(), LibraryError>;

    /// Most recent first, each once.
    fn picked(&self) -> Result<Vec<SearchPick>, LibraryError>;
}
