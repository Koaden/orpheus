use orpheus_application::{Origin, Session, SessionError};
use orpheus_domain::{Album, AlbumId, AlbumPage, Artist, ArtistId, ArtistPage};
use orpheus_tests::{AlwaysFirst, track};

use crate::fakes::{FixedCatalog, Listener, MemoryLibrary, RecordingPlayer, UrlFromId};

fn album() -> Album {
    Album {
        id: AlbumId::new("album"),
        title: "Moments".into(),
        artist: "Hollow Coves".into(),
        kind: "Album".into(),
        year: Some("2019".into()),
        cover: None,
    }
}

fn artist() -> Artist {
    Artist {
        id: ArtistId::new("artist"),
        name: "Hollow Coves".into(),
        cover: None,
    }
}

fn browsing(player: &RecordingPlayer) -> Listener {
    let catalog = FixedCatalog {
        artist: Some(ArtistPage {
            artist: artist(),
            album_count: None,
            tracks: vec![track("a"), track("b")],
            albums: vec![album()],
        }),
        album: Some(AlbumPage {
            album: album(),
            artist_id: Some(artist().id),
            tracks: vec![track("c"), track("d")],
        }),
        ..FixedCatalog::default()
    };
    let library = MemoryLibrary::default();
    Session::new(catalog, UrlFromId, player.clone(), AlwaysFirst, library)
}

#[test]
fn plays_an_artist_from_the_chosen_popular_track() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = browsing(&player);

    session.play_artist(&artist().id, 1)?;

    assert_eq!(vec!["youtube:b"], *player.played.borrow());
    let origin = Origin::Artist("Hollow Coves".into());
    assert_eq!(Some(&origin), session.source());
    Ok(())
}

#[test]
fn plays_an_album_under_its_title() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = browsing(&player);

    session.play_album(&album().id, 0)?;

    assert_eq!(vec!["youtube:c"], *player.played.borrow());
    assert_eq!(Some(&Origin::Album("Moments".into())), session.source());
    Ok(())
}

#[test]
fn keeps_the_artist_followed_and_the_album_saved_from_their_pages() -> Result<(), SessionError> {
    let mut session = browsing(&RecordingPlayer::default());

    session.follow_artist(&artist().id)?;
    session.save_album(&album().id)?;

    assert_eq!(vec![artist()], session.collection.artists()?);
    assert_eq!(vec![album()], session.collection.albums()?);
    Ok(())
}
