use orpheus_domain::{
    AudioPlayer, CollectionLibrary, Discography, DownloadLibrary, GenreGuide, ListeningHistory,
    PlayLog, PlaylistLibrary, Randomness, ResumeMemory, SearchLog, StreamResolver, SuggestionCache,
    TrackCatalog,
};

/// What a platform builds the session on.
pub trait Ports {
    type Catalog: TrackCatalog + Discography + GenreGuide + Clone + Send + 'static;
    type Resolver: StreamResolver + Send + Sync + 'static;
    type Player: AudioPlayer;
    type Randomness: Randomness;
    type Library: Library;
}

/// Everything the session keeps between launches.
pub trait Library:
    ListeningHistory
    + PlayLog
    + SearchLog
    + PlaylistLibrary
    + DownloadLibrary
    + CollectionLibrary
    + ResumeMemory
    + SuggestionCache
    + Clone
{
}

impl<L> Library for L where
    L: ListeningHistory
        + PlayLog
        + SearchLog
        + PlaylistLibrary
        + DownloadLibrary
        + CollectionLibrary
        + ResumeMemory
        + SuggestionCache
        + Clone
{
}
