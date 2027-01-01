//! Business model and ports. No IO.

mod errors;
mod models;
mod ports;

pub use errors::{
    CatalogError, DownloadError, HistoryError, LibraryError, LyricsError, PlayerError,
    PlaylistError, QueueError, ResolveError,
};
pub use models::{
    ALBUM_ARTISTS, ALBUMS, AfterFailure, Album, AlbumId, AlbumPage, AlbumSuggestions, Artist,
    ArtistHabit, ArtistId, ArtistPage, Credit, FailureStreak, GENRE_ARTISTS, GENRE_MIX_SIZE,
    GENRE_MIXES, GenrePlaylist, GenreSuggestions, Heard, KeptMix, Listen, LyricLine, Lyrics,
    LyricsCandidate, MIXES, MixLink, MixOffer, MixSubject, PlainLyrics, Played, Playlist,
    PlaylistArt, PlaylistId, PlaylistName, PlaylistPicture, Queue, QueueSnapshot, RadioNeed,
    Repeat, ResumePoint, SearchPick, SearchResults, Seeds, SongName, Source, StreamUrl,
    SyncedLyrics, Taste, Track, TrackId, Version, Volume, blend, habits, is_on_device, pick_albums,
    pick_downloaded, pick_genres,
};
pub use ports::{
    AudioPlayer, CollectionLibrary, Discography, DownloadLibrary, GenreGuide, ListeningHistory,
    LyricsLibrary, LyricsSource, PlayLog, PlayerStatus, PlaylistLibrary, Randomness, ResumeMemory,
    SearchLog, StreamNeed, StreamResolver, SuggestionCache, TrackCatalog, TrackFiles,
    VolumeControl, VolumeMemory,
};
