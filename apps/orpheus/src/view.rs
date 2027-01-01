use std::collections::BTreeSet;

use orpheus_application::{Around, ListedPlaylist, Origin, RecentCollection};
use std::time::Duration;

use orpheus_domain::{
    Album, AlbumPage, Artist, ArtistPage, DeviceKind, Elsewhere, Lyrics, MixOffer, MixSubject,
    PairedDevice, PlaylistArt, Repeat, SearchPick, Track,
};
use serde::{Deserialize, Serialize};

use crate::platform::{self, Session};

/// What the page shows.
#[derive(Clone, Serialize)]
pub struct View {
    #[serde(flatten)]
    stage: Stage,
    #[serde(flatten)]
    marks: Marks,
}

/// What is heard and found. It is all in memory.
#[derive(Clone, PartialEq, Serialize)]
pub struct Stage {
    results: Vec<TrackView>,
    /// What the search found besides tracks.
    artists: Vec<ArtistView>,
    albums: Vec<AlbumView>,
    queue: Vec<TrackView>,
    /// Position of the current track in the queue.
    position: usize,
    /// How many of the tracks after it were added by hand.
    added: usize,
    now: Option<TrackView>,
    /// The track the next button leads to, unknown until the radio has answered.
    following: Option<TrackView>,
    can_skip: bool,
    shuffle: bool,
    repeat: RepeatMode,
    /// The search the queue was started from.
    source: Option<OriginView>,
    /// None where the device sets the volume.
    volume: Option<u8>,
}

/// What the library says of what is shown: identifiers of what is kept.
#[derive(Clone, Serialize)]
pub struct Marks {
    followed: BTreeSet<String>,
    kept_albums: BTreeSet<String>,
    /// The tracks in the liked songs.
    liked: BTreeSet<String>,
    downloaded: BTreeSet<String>,
}

/// The domain's `Repeat`, as the page says it.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl From<Repeat> for RepeatMode {
    fn from(repeat: Repeat) -> Self {
        match repeat {
            Repeat::Off => Self::Off,
            Repeat::All => Self::All,
            Repeat::One => Self::One,
        }
    }
}

impl From<RepeatMode> for Repeat {
    fn from(mode: RepeatMode) -> Self {
        match mode {
            RepeatMode::Off => Self::Off,
            RepeatMode::All => Self::All,
            RepeatMode::One => Self::One,
        }
    }
}

#[derive(Clone, PartialEq, Serialize)]
pub struct TrackView {
    id: String,
    title: String,
    artist: String,
    seconds: Option<u64>,
    cover: Option<String>,
    artist_id: Option<String>,
    credits: Vec<CreditView>,
    album: Option<String>,
}

#[derive(Clone, PartialEq, Serialize)]
pub struct CreditView {
    name: String,
    artist_id: Option<String>,
}

/// The other device whose listening is proposed here.
#[derive(Serialize, Clone, PartialEq)]
pub struct OfferView {
    id: String,
    kind: &'static str,
    title: String,
    /// Seconds into the track.
    position: u64,
}

impl From<&Elsewhere> for OfferView {
    fn from(elsewhere: &Elsewhere) -> Self {
        let playback = &elsewhere.playback;
        let current = playback.queue.tracks.get(playback.queue.position);
        Self {
            id: elsewhere.device.to_string(),
            kind: kind_of(elsewhere.kind),
            title: current.map_or_else(String::new, |track| track.title.clone()),
            position: playback.position.as_secs(),
        }
    }
}

/// A paired device as it can be listened on right now.
#[derive(Serialize)]
pub struct AroundView {
    id: String,
    kind: &'static str,
    reached: bool,
    playing: bool,
}

impl From<&Around> for AroundView {
    fn from(around: &Around) -> Self {
        Self {
            id: around.device.to_string(),
            kind: kind_of(around.kind),
            reached: around.reached,
            playing: around.playing,
        }
    }
}

fn kind_of(kind: DeviceKind) -> &'static str {
    match kind {
        DeviceKind::Computer => "computer",
        DeviceKind::Phone => "phone",
    }
}

/// A paired device. Its key stays here.
#[derive(Serialize)]
pub struct DeviceView {
    id: String,
    kind: &'static str,
    /// Seconds since 1970 of the last exchange.
    synced: Option<u64>,
}

impl From<&PairedDevice> for DeviceView {
    fn from(device: &PairedDevice) -> Self {
        Self {
            id: device.id.to_string(),
            kind: kind_of(device.kind),
            synced: device.synced,
        }
    }
}

impl From<&Session> for View {
    fn from(session: &Session) -> Self {
        Self {
            stage: session.into(),
            marks: session.into(),
        }
    }
}

impl From<&Session> for Stage {
    fn from(session: &Session) -> Self {
        let browsing = session.browsing();
        Self {
            results: browsing.results().iter().map(TrackView::from).collect(),
            artists: browsing
                .found_artists()
                .iter()
                .map(ArtistView::from)
                .collect(),
            albums: browsing
                .found_albums()
                .iter()
                .map(AlbumView::from)
                .collect(),
            queue: session.queue().tracks().map(TrackView::from).collect(),
            position: session.queue().position(),
            added: session.queue().added_count(),
            now: session.play_track().current().map(TrackView::from),
            following: session.queue().following().map(TrackView::from),
            can_skip: session.queue().can_skip(),
            shuffle: session.queue().is_shuffled(),
            repeat: session.queue().repeat().into(),
            source: session.source().map(OriginView::from),
            volume: platform::volume(session),
        }
    }
}

impl From<&Session> for Marks {
    /// Nothing marked is better than no view at all.
    fn from(session: &Session) -> Self {
        Self {
            followed: session
                .collection()
                .artists()
                .unwrap_or_default()
                .iter()
                .map(|artist| artist.id.to_string())
                .collect(),
            kept_albums: session
                .collection()
                .albums()
                .unwrap_or_default()
                .iter()
                .map(|album| album.id.to_string())
                .collect(),
            liked: session
                .playlists()
                .liked()
                .unwrap_or_default()
                .iter()
                .map(ToString::to_string)
                .collect(),
            downloaded: session
                .on_device()
                .ids()
                .unwrap_or_default()
                .iter()
                .map(ToString::to_string)
                .collect(),
        }
    }
}

impl From<&Track> for TrackView {
    fn from(track: &Track) -> Self {
        Self {
            id: track.id().to_string(),
            title: track.title.clone(),
            artist: track.artist.clone(),
            seconds: track.duration.map(|duration| duration.as_secs()),
            cover: track.cover.clone(),
            artist_id: track.artist_id.as_ref().map(ToString::to_string),
            credits: track
                .credits
                .iter()
                .map(|credit| CreditView {
                    name: credit.name.clone(),
                    artist_id: credit.artist_id.as_ref().map(ToString::to_string),
                })
                .collect(),
            album: track.album.as_ref().map(ToString::to_string),
        }
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(tag = "kind", content = "name", rename_all = "snake_case")]
pub enum OriginView {
    Search(String),
    /// No name for the liked songs.
    Playlist(Option<String>),
    Downloads,
    Artist(String),
    Album(String),
    Mix(String),
}

impl From<&Origin> for OriginView {
    fn from(origin: &Origin) -> Self {
        match origin {
            Origin::Search(query) => Self::Search(query.clone()),
            Origin::Downloads => Self::Downloads,
            Origin::Artist(name) => Self::Artist(name.clone()),
            Origin::Album(title) => Self::Album(title.clone()),
            Origin::Mix(artist) => Self::Mix(artist.clone()),
            Origin::Playlist { name, .. } => {
                Self::Playlist(name.as_ref().map(|name| name.as_str().to_owned()))
            }
        }
    }
}

#[derive(Serialize)]
pub struct PlaylistView {
    pub id: String,
    pub liked: bool,
    /// None for the liked songs.
    pub name: Option<String>,
    pub size: usize,
    /// None, one image, or the four of a mosaic.
    pub art: Vec<String>,
    /// Whether its listener chose the image.
    pub pictured: bool,
    /// Whether it plays shuffled.
    pub shuffle: bool,
    /// Whether the track asked about is in it.
    pub holds: bool,
    /// Whether every track of it is on the device.
    pub downloaded: bool,
    /// The artist of the mix it was kept from.
    pub mix: Option<String>,
}

impl From<ListedPlaylist> for PlaylistView {
    fn from(listed: ListedPlaylist) -> Self {
        let playlist = listed.playlist;
        let liked = playlist.id.is_liked();
        let pictured = matches!(playlist.art, PlaylistArt::Picture(_));
        let art = match playlist.art {
            PlaylistArt::Picture(picture) => vec![picture.as_str().to_owned()],
            PlaylistArt::Mosaic(covers) => covers.into(),
            PlaylistArt::Cover(cover) => vec![cover],
            PlaylistArt::Blank => Vec::new(),
        };
        Self {
            id: playlist.id.to_string(),
            liked,
            name: playlist.name.map(|name| name.as_str().to_owned()),
            size: playlist.size,
            art,
            pictured,
            shuffle: playlist.shuffled,
            holds: listed.holds,
            downloaded: listed.downloaded,
            mix: playlist.mix.map(|mix| mix.subject.key()),
        }
    }
}

#[derive(Clone, PartialEq, Serialize)]
pub struct ArtistView {
    id: String,
    name: String,
    cover: Option<String>,
}

impl From<&Artist> for ArtistView {
    fn from(artist: &Artist) -> Self {
        Self {
            id: artist.id.to_string(),
            name: artist.name.clone(),
            cover: artist.cover.clone(),
        }
    }
}

#[derive(Clone, PartialEq, Serialize)]
pub struct AlbumView {
    id: String,
    title: String,
    artist: String,
    kind: String,
    year: Option<String>,
    cover: Option<String>,
}

impl From<&Album> for AlbumView {
    fn from(album: &Album) -> Self {
        Self {
            id: album.id.to_string(),
            title: album.title.clone(),
            artist: album.artist.clone(),
            kind: album.kind.clone(),
            year: album.year.clone(),
            cover: album.cover.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct ArtistPageView {
    artist: ArtistView,
    album_count: Option<u32>,
    tracks: Vec<TrackView>,
    albums: Vec<AlbumView>,
}

impl From<&ArtistPage> for ArtistPageView {
    fn from(page: &ArtistPage) -> Self {
        Self {
            artist: (&page.artist).into(),
            album_count: page.album_count,
            tracks: page.tracks.iter().map(TrackView::from).collect(),
            albums: page.albums.iter().map(AlbumView::from).collect(),
        }
    }
}

#[derive(Serialize)]
pub struct AlbumPageView {
    album: AlbumView,
    artist_id: Option<String>,
    seconds: Option<u64>,
    tracks: Vec<TrackView>,
}

impl From<&AlbumPage> for AlbumPageView {
    fn from(page: &AlbumPage) -> Self {
        Self {
            album: (&page.album).into(),
            artist_id: page.artist_id.as_ref().map(ToString::to_string),
            seconds: page.duration().map(|duration| duration.as_secs()),
            tracks: page.tracks.iter().map(TrackView::from).collect(),
        }
    }
}

/// What the library keeps besides playlists.
#[derive(Serialize)]
pub struct CollectionView {
    pub artists: Vec<ArtistView>,
    pub albums: Vec<AlbumView>,
}

/// A mix offered around an artist or a genre.
#[derive(Serialize)]
pub struct MixView {
    id: String,
    name: String,
    cover: Option<String>,
}

impl From<&MixOffer> for MixView {
    fn from(offer: &MixOffer) -> Self {
        Self {
            id: offer.subject.key(),
            name: offer.subject.name().to_owned(),
            cover: offer.cover.clone(),
        }
    }
}

/// The page of one mix.
#[derive(Serialize)]
pub struct MixPageView {
    id: String,
    name: String,
    cover: Option<String>,
    seconds: Option<u64>,
    tracks: Vec<TrackView>,
}

impl MixPageView {
    /// The cover is that of the track the mix was made from, which the catalog gives
    /// first. The tracks are in the order they would be played.
    pub fn new(subject: &MixSubject, cover: Option<String>, tracks: &[Track]) -> Self {
        let durations: Option<Vec<Duration>> = tracks.iter().map(|track| track.duration).collect();
        Self {
            id: subject.key(),
            name: subject.name().to_owned(),
            cover,
            seconds: durations.map(|all| all.iter().sum::<Duration>().as_secs()),
            tracks: tracks.iter().map(TrackView::from).collect(),
        }
    }
}

/// A playlist or album played lately, under the name of which it is.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RecentView {
    Playlist(PlaylistView),
    Album(AlbumView),
}

impl From<RecentCollection> for RecentView {
    fn from(recent: RecentCollection) -> Self {
        match recent {
            RecentCollection::Playlist(listed) => Self::Playlist(listed.into()),
            RecentCollection::Album(album) => Self::Album((&album).into()),
        }
    }
}

/// What was picked from a search, under the name of what it is.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PickView {
    Track(TrackView),
    Artist(ArtistView),
    Album(AlbumView),
}

impl From<&SearchPick> for PickView {
    fn from(pick: &SearchPick) -> Self {
        match pick {
            SearchPick::Track(track) => Self::Track(track.into()),
            SearchPick::Artist(artist) => Self::Artist(artist.into()),
            SearchPick::Album(album) => Self::Album(album.into()),
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum LyricsView {
    Synced { lines: Vec<LyricLineView> },
    Plain { text: String },
    Instrumental,
    None,
}

#[derive(Serialize)]
pub struct LyricLineView {
    milliseconds: u64,
    text: String,
}

impl From<Option<&Lyrics>> for LyricsView {
    fn from(lyrics: Option<&Lyrics>) -> Self {
        match lyrics {
            Some(Lyrics::Synced(synced)) => Self::Synced {
                lines: synced
                    .lines()
                    .iter()
                    .map(|line| LyricLineView {
                        milliseconds: u64::try_from(line.at.as_millis()).unwrap_or(u64::MAX),
                        text: line.text.clone(),
                    })
                    .collect(),
            },
            Some(Lyrics::Plain(plain)) => Self::Plain {
                text: plain.text().to_owned(),
            },
            Some(Lyrics::Instrumental) => Self::Instrumental,
            None => Self::None,
        }
    }
}

#[cfg(test)]
mod tests;
