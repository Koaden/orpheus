use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PlaylistError {
    #[error("a playlist needs a name")]
    BlankName,
    #[error("the liked songs cannot be deleted")]
    LikedSongsStay,
}
