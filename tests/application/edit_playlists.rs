use orpheus_application::{EditPlaylists, EditPlaylistsError};
use orpheus_domain::{PlaylistArt, PlaylistError, PlaylistId, PlaylistName};
use orpheus_tests::track;

use crate::fakes::MemoryLibrary;

fn playlists() -> EditPlaylists<MemoryLibrary> {
    EditPlaylists::new(MemoryLibrary::default())
}

#[test]
fn counts_a_track_as_liked_only_while_the_liked_songs_hold_it() -> Result<(), EditPlaylistsError> {
    let mut playlists = playlists();
    let evening = playlists.create("Evening")?;
    playlists.add(&evening, &track("a"))?;
    assert!(playlists.liked()?.is_empty());

    playlists.add(&PlaylistId::liked(), &track("a"))?;
    assert!(playlists.liked()?.contains(track("a").id()));
    playlists.remove(&PlaylistId::liked(), track("a").id())?;
    assert!(playlists.liked()?.is_empty());
    Ok(())
}

#[test]
fn refuses_a_playlist_without_a_name() {
    let refused = playlists().create("  ");

    assert!(matches!(
        refused,
        Err(EditPlaylistsError::Playlist(PlaylistError::BlankName))
    ));
}

#[test]
fn keeps_the_liked_songs() {
    let refused = playlists().delete(&PlaylistId::liked());

    assert!(matches!(
        refused,
        Err(EditPlaylistsError::Playlist(PlaylistError::LikedSongsStay))
    ));
}

#[test]
fn shows_the_chosen_picture_until_it_is_removed() -> Result<(), EditPlaylistsError> {
    let mut playlists = playlists();
    let evening = playlists.create("Evening")?;
    let art = |playlists: &EditPlaylists<MemoryLibrary>| {
        let listed = playlists.all()?;
        Ok::<_, EditPlaylistsError>(listed.into_iter().nth(1).map(|playlist| playlist.art))
    };

    playlists.set_picture(&evening, Some("data:image/png;base64,AAAA"))?;
    assert!(matches!(art(&playlists)?, Some(PlaylistArt::Picture(_))));

    playlists.set_picture(&evening, None)?;
    assert_eq!(Some(PlaylistArt::Blank), art(&playlists)?);
    Ok(())
}

#[test]
fn leaves_the_liked_songs_their_heart() {
    let refused = playlists().set_picture(&PlaylistId::liked(), None);

    assert!(matches!(
        refused,
        Err(EditPlaylistsError::Playlist(
            PlaylistError::LikedSongsKeepTheirHeart
        ))
    ));
}

#[test]
fn keeps_the_name_of_the_liked_songs() {
    let refused = playlists().rename(&PlaylistId::liked(), "Mine");

    assert!(matches!(
        refused,
        Err(EditPlaylistsError::Playlist(
            PlaylistError::LikedSongsKeepTheirName
        ))
    ));
}

#[test]
fn renames_a_playlist() -> Result<(), EditPlaylistsError> {
    let mut playlists = playlists();
    let evening = playlists.create("Evening")?;

    playlists.rename(&evening, " Night ")?;

    let name = playlists.all()?.pop().and_then(|listed| listed.name);
    assert_eq!(Some("Night"), name.as_ref().map(PlaylistName::as_str));
    Ok(())
}
