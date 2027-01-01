use orpheus_domain::{
    CatalogError, DownloadError, HistoryError, LibraryError, LyricsError, PlayerError,
    PlaylistError, ResolveError, SyncError,
};

use crate::download_tracks::DownloadTracksError;
use crate::edit_playlists::EditPlaylistsError;
use crate::play_queue::PlayQueueError;
use crate::play_track::PlayTrackError;
use crate::session::SessionError;
use crate::sync_devices::SyncDevicesError;

/// What an interface tells a listener about a failure, whatever the words of the error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    Offline,
    NoArtistPage,
    Catalog,
    Stream,
    Download,
    Lyrics,
    Player,
    BlankName,
    Picture,
    /// What was picked is not there anymore.
    Gone,
    /// No paired or pairing device answered.
    DeviceAway,
    /// The code typed is not the one shown, or the device was forgotten.
    PairingRefused,
    /// One of the two devices needs an update.
    OtherVersion,
    /// Nothing more useful can be said.
    Other,
}

impl Problem {
    pub const ALL: [Self; 14] = [
        Self::Offline,
        Self::NoArtistPage,
        Self::Catalog,
        Self::Stream,
        Self::Download,
        Self::Lyrics,
        Self::Player,
        Self::BlankName,
        Self::Picture,
        Self::Gone,
        Self::DeviceAway,
        Self::PairingRefused,
        Self::OtherVersion,
        Self::Other,
    ];

    /// The stable name an interface chooses its own words by.
    pub fn code(self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::NoArtistPage => "noArtist",
            Self::Catalog => "catalog",
            Self::Stream => "stream",
            Self::Download => "download",
            Self::Lyrics => "lyrics",
            Self::Player => "player",
            Self::BlankName => "blankName",
            Self::Picture => "picture",
            Self::Gone => "gone",
            Self::DeviceAway => "deviceAway",
            Self::PairingRefused => "pairingRefused",
            Self::OtherVersion => "otherVersion",
            Self::Other => "other",
        }
    }
}

impl From<&CatalogError> for Problem {
    fn from(error: &CatalogError) -> Self {
        match error {
            CatalogError::Unavailable(_) => Self::Catalog,
            CatalogError::NoArtistPage => Self::NoArtistPage,
        }
    }
}

impl From<&ResolveError> for Problem {
    fn from(_: &ResolveError) -> Self {
        Self::Stream
    }
}

impl From<&PlayerError> for Problem {
    fn from(_: &PlayerError) -> Self {
        Self::Player
    }
}

impl From<&DownloadError> for Problem {
    fn from(_: &DownloadError) -> Self {
        Self::Download
    }
}

impl From<&LyricsError> for Problem {
    fn from(_: &LyricsError) -> Self {
        Self::Lyrics
    }
}

impl From<&LibraryError> for Problem {
    fn from(_: &LibraryError) -> Self {
        Self::Other
    }
}

impl From<&HistoryError> for Problem {
    fn from(_: &HistoryError) -> Self {
        Self::Other
    }
}

impl From<&PlaylistError> for Problem {
    fn from(error: &PlaylistError) -> Self {
        match error {
            PlaylistError::BlankName => Self::BlankName,
            PlaylistError::PictureRefused => Self::Picture,
            // The interface offers none of these on the liked songs.
            PlaylistError::LikedSongsStay
            | PlaylistError::LikedSongsKeepTheirName
            | PlaylistError::LikedSongsKeepTheirHeart => Self::Other,
        }
    }
}

impl From<&EditPlaylistsError> for Problem {
    fn from(error: &EditPlaylistsError) -> Self {
        match error {
            EditPlaylistsError::Playlist(error) => error.into(),
            EditPlaylistsError::Library(error) => error.into(),
        }
    }
}

impl From<&PlayTrackError> for Problem {
    fn from(error: &PlayTrackError) -> Self {
        match error {
            PlayTrackError::Offline => Self::Offline,
            PlayTrackError::Resolve(error) => error.into(),
            PlayTrackError::Player(error) => error.into(),
        }
    }
}

impl From<&PlayQueueError> for Problem {
    fn from(error: &PlayQueueError) -> Self {
        match error {
            PlayQueueError::Queue(_) => Self::Other,
            PlayQueueError::Catalog(error) => error.into(),
            PlayQueueError::Track(error) => error.into(),
        }
    }
}

impl From<&DownloadTracksError> for Problem {
    fn from(error: &DownloadTracksError) -> Self {
        match error {
            DownloadTracksError::Download(error) => error.into(),
            DownloadTracksError::Library(error) => error.into(),
        }
    }
}

impl From<&SessionError> for Problem {
    fn from(error: &SessionError) -> Self {
        match error {
            SessionError::UnknownResult
            | SessionError::UnknownTrack
            | SessionError::UnknownMix
            | SessionError::EmptyMix => Self::Gone,
            SessionError::History(error) => error.into(),
            SessionError::Library(error) => error.into(),
            SessionError::EditPlaylists(error) => error.into(),
            SessionError::PlayTrack(error) => error.into(),
            SessionError::PlayQueue(error) => error.into(),
        }
    }
}

impl From<&SyncError> for Problem {
    fn from(error: &SyncError) -> Self {
        match error {
            SyncError::Unreachable => Self::DeviceAway,
            SyncError::Refused => Self::PairingRefused,
            SyncError::Incompatible => Self::OtherVersion,
            SyncError::Failed(_) => Self::Other,
        }
    }
}

impl From<&SyncDevicesError> for Problem {
    fn from(error: &SyncDevicesError) -> Self {
        match error {
            SyncDevicesError::Sync(error) => error.into(),
            SyncDevicesError::Library(error) => error.into(),
        }
    }
}
