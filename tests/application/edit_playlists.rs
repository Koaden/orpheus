use orpheus_application::{EditPlaylists, EditPlaylistsError};
use orpheus_domain::{PlaylistError, PlaylistId};
use orpheus_tests::track;

use crate::fakes::MemoryLibrary;

fn playlists() -> EditPlaylists<MemoryLibrary> {
    EditPlaylists::new(MemoryLibrary::default())
}

#[test]
fn counts_a_track_as_saved_while_a_playlist_holds_it() -> Result<(), EditPlaylistsError> {
    let mut playlists = playlists();
    let evening = playlists.create("Evening")?;
    playlists.add(&evening, &track("a"))?;

    assert!(playlists.saved()?.contains(&track("a").id));
    playlists.remove(&evening, &track("a").id)?;
    assert!(playlists.saved()?.is_empty());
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
