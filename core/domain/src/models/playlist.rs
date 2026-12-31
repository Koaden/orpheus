use std::fmt;

use super::MixSubject;
use crate::{PlaylistError, Track, TrackId};

/// Chosen by whoever keeps the playlists, except for the one every listener has.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlaylistId(String);

const LIKED: &str = "liked";

impl PlaylistId {
    /// None for a blank one, which names nothing.
    pub fn new(id: impl Into<String>) -> Option<Self> {
        let id = id.into();
        (!id.trim().is_empty()).then_some(Self(id))
    }

    /// The playlist the quick add button fills. It is always there.
    pub fn liked() -> Self {
        Self(LIKED.to_owned())
    }

    pub fn is_liked(&self) -> bool {
        self.0 == LIKED
    }

    pub fn ensure_deletable(&self) -> Result<(), PlaylistError> {
        self.refuse_for_liked(PlaylistError::LikedSongsStay)
    }

    pub fn ensure_renamable(&self) -> Result<(), PlaylistError> {
        self.refuse_for_liked(PlaylistError::LikedSongsKeepTheirName)
    }

    pub fn ensure_picturable(&self) -> Result<(), PlaylistError> {
        self.refuse_for_liked(PlaylistError::LikedSongsKeepTheirHeart)
    }

    fn refuse_for_liked(&self, refusal: PlaylistError) -> Result<(), PlaylistError> {
        if self.is_liked() {
            return Err(refusal);
        }
        Ok(())
    }
}

impl fmt::Display for PlaylistId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Never blank, and without surrounding spaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistName(String);

impl PlaylistName {
    pub fn new(name: &str) -> Result<Self, PlaylistError> {
        match name.trim() {
            "" => Err(PlaylistError::BlankName),
            trimmed => Ok(Self(trimmed.to_owned())),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An image chosen for a playlist, as a data URL small enough to keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistPicture(String);

const PICTURE_LIMIT: usize = 1_000_000;

impl PlaylistPicture {
    pub fn new(url: impl Into<String>) -> Result<Self, PlaylistError> {
        let url = url.into();
        if !url.starts_with("data:image/") || url.len() > PICTURE_LIMIT {
            return Err(PlaylistError::PictureRefused);
        }
        Ok(Self(url))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The covers a mosaic is made of.
const MOSAIC: usize = 4;

/// The mix a playlist was kept from, which it stays tied to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixLink {
    pub subject: MixSubject,
    /// The one the mix is shown with.
    pub cover: Option<String>,
}

/// What stands for a playlist where it is listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaylistArt {
    /// The image its listener chose.
    Picture(PlaylistPicture),
    /// The first covers of its tracks, all different.
    Mosaic([String; MOSAIC]),
    /// The cover of its first track, too few being different for a mosaic.
    Cover(String),
    /// Nothing to show yet.
    Blank,
}

impl PlaylistArt {
    /// A kept mix looks like the mix, whatever its tracks, unless an image is chosen.
    pub fn of_playlist(
        picture: Option<PlaylistPicture>,
        mix: Option<&MixLink>,
        covers: impl IntoIterator<Item = String>,
    ) -> Self {
        match mix.and_then(|mix| mix.cover.clone()) {
            Some(cover) => Self::of(picture, [cover]),
            None => Self::of(picture, covers),
        }
    }

    /// From the image chosen, and the covers of the tracks in their order.
    pub fn of(picture: Option<PlaylistPicture>, covers: impl IntoIterator<Item = String>) -> Self {
        if let Some(picture) = picture {
            return Self::Picture(picture);
        }
        let mut different: Vec<String> = Vec::new();
        for cover in covers {
            if !different.contains(&cover) {
                different.push(cover);
            }
            if different.len() == MOSAIC {
                break;
            }
        }
        match <[String; MOSAIC]>::try_from(different) {
            Ok(mosaic) => Self::Mosaic(mosaic),
            Err(few) => few.into_iter().next().map_or(Self::Blank, Self::Cover),
        }
    }
}

/// A playlist as it is listed, without its tracks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    pub id: PlaylistId,
    /// None for the liked songs, which each interface names.
    pub name: Option<PlaylistName>,
    pub size: usize,
    pub art: PlaylistArt,
    pub mix: Option<MixLink>,
    /// Whether it plays shuffled, whatever the others do.
    pub shuffled: bool,
}

/// A list is on the device when every one of its tracks is. An empty one is not.
pub fn is_on_device(tracks: &[Track], kept: impl Fn(&TrackId) -> bool) -> bool {
    !tracks.is_empty() && tracks.iter().all(|track| kept(track.id()))
}
