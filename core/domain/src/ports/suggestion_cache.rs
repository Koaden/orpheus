use crate::{AlbumSuggestions, GenreSuggestions, KeptMix, LibraryError};

/// The suggestions made, kept so as not to be asked again at every visit.
pub trait SuggestionCache {
    fn album_suggestions(&self) -> Result<Option<AlbumSuggestions>, LibraryError>;
    fn keep_album_suggestions(
        &mut self,
        suggestions: &AlbumSuggestions,
    ) -> Result<(), LibraryError>;
    fn genre_suggestions(&self) -> Result<Option<GenreSuggestions>, LibraryError>;
    fn keep_genre_suggestions(
        &mut self,
        suggestions: &GenreSuggestions,
    ) -> Result<(), LibraryError>;
    fn mixes(&self) -> Result<Vec<KeptMix>, LibraryError>;
    /// Replaces those kept before.
    fn keep_mixes(&mut self, mixes: &[KeptMix]) -> Result<(), LibraryError>;
}
