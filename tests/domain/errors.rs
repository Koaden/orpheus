use orpheus_domain::{
    CatalogError, DownloadError, HistoryError, LibraryError, LyricsError, PlayerError,
    PlaylistError, QueueError, ResolveError,
};

#[test]
fn says_which_part_failed() {
    let cause = || "offline".to_owned();

    assert_eq!(
        "catalog unavailable: offline",
        CatalogError::Unavailable(cause()).to_string()
    );
    assert_eq!(
        "cannot get an audio stream: offline",
        ResolveError(cause()).to_string()
    );
    assert_eq!(
        "audio player failed: offline",
        PlayerError(cause()).to_string()
    );
    assert_eq!(
        "download failed: offline",
        DownloadError(cause()).to_string()
    );
    assert_eq!("library failed: offline", LibraryError(cause()).to_string());
    assert_eq!(
        "lyrics lookup failed: offline",
        LyricsError(cause()).to_string()
    );
    assert_eq!(
        "listening history failed: offline",
        HistoryError(cause()).to_string()
    );
}

#[test]
fn says_what_was_refused() {
    let refusals = [
        (PlaylistError::BlankName, "a playlist needs a name"),
        (
            PlaylistError::LikedSongsStay,
            "the liked songs cannot be deleted",
        ),
        (
            PlaylistError::LikedSongsKeepTheirName,
            "the liked songs keep their name",
        ),
        (
            PlaylistError::LikedSongsKeepTheirHeart,
            "the liked songs keep their heart",
        ),
        (
            PlaylistError::PictureRefused,
            "this image cannot be used, or is too large",
        ),
    ];

    for (refusal, message) in refusals {
        assert_eq!(message, refusal.to_string());
    }
    assert_eq!(
        "there is no artist page for this channel",
        CatalogError::NoArtistPage.to_string()
    );
    assert_eq!(
        "there is no track at this position",
        QueueError::UnknownPosition.to_string()
    );
}
