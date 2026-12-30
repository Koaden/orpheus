use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PlaylistError {
    #[error("a playlist needs a name")]
    BlankName,
    #[error("the liked songs cannot be deleted")]
    LikedSongsStay,
    #[error("the liked songs keep their name")]
    LikedSongsKeepTheirName,
    #[error("the liked songs keep their heart")]
    LikedSongsKeepTheirHeart,
    #[error("this image cannot be used, or is too large")]
    PictureRefused,
}
