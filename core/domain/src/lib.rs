//! Business model and ports. No IO.

mod errors;
mod models;
mod ports;

pub use errors::{
    CatalogError, DownloadError, HistoryError, LibraryError, LyricsError, PlayerError,
    PlaylistError, QueueError, ResolveError, SyncError,
};
pub use models::{
    ALBUM_ARTISTS, ALBUMS, AfterFailure, Album, AlbumId, AlbumPage, AlbumSuggestions, Artist,
    ArtistHabit, ArtistId, ArtistPage, Credit, DeviceId, DeviceKind, Elsewhere, Event,
    FailureStreak, GENRE_ARTISTS, GENRE_MIX_SIZE, GENRE_MIXES, GenrePlaylist, GenreSuggestions,
    Heard, KeptMix, Listen, LyricLine, Lyrics, LyricsCandidate, MIXES, Merged, MixLink, MixOffer,
    MixSubject, PairedDevice, PairingCode, PlainLyrics, Playback, Played, Playlist, PlaylistArt,
    PlaylistId, PlaylistName, PlaylistPicture, Queue, QueueSnapshot, RadioNeed, Repeat,
    ResumePoint, SYNC_PROTOCOL, SearchPick, SearchResults, Seeds, SongName, Source, StreamUrl,
    SyncKey, SyncMessage, SyncedLyrics, Taste, Track, TrackId, Version, VersionVector, Volume,
    blend, habits, is_on_device, pick_albums, pick_downloaded, pick_genres,
};
pub use ports::{
    AudioPlayer, CollectionLibrary, DeviceRegistry, Discography, DownloadLibrary, EventLog,
    GenreGuide, ListeningHistory, LyricsLibrary, LyricsSource, PeerChannel, PeerNetwork, PlayLog,
    PlayerControl, PlayerStatus, PlaylistLibrary, Randomness, ResumeMemory, SearchLog, StreamNeed,
    StreamResolver, SuggestionCache, TrackCatalog, TrackFiles, VolumeControl, VolumeMemory,
};
