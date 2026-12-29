use orpheus_domain::{AlbumId, ArtistId, PlaylistId, Randomness, Source, Track, TrackId};

/// A track titled after its video id.
pub fn track(video_id: &str) -> Track {
    let source = Source::YouTube {
        video_id: video_id.into(),
    };
    Track::new(video_id, "Artist", None, source)
        .with_cover(format!("https://i.ytimg.com/vi/{video_id}/mqdefault.jpg"))
}

pub fn artist_id(id: &str) -> ArtistId {
    ArtistId::new(id).expect("a test names its artists")
}

pub fn album_id(id: &str) -> AlbumId {
    AlbumId::new(id).expect("a test names its albums")
}

pub fn playlist_id(id: impl Into<String>) -> PlaylistId {
    PlaylistId::new(id).expect("a test names its playlists")
}

/// The identifier of [`track`].
pub fn track_id(video_id: &str) -> TrackId {
    track(video_id).id().clone()
}

pub struct AlwaysFirst;

impl Randomness for AlwaysFirst {
    fn below(&mut self, _bound: usize) -> usize {
        0
    }
}
