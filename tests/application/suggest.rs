use std::error::Error;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use orpheus_application::{AlbumRefresh, GenreRefresh, Origin, Session, SessionError};
use orpheus_domain::{
    Album, Artist, ArtistPage, CollectionLibrary, GenrePlaylist, Listen, ListeningHistory,
    MixSubject, PlaylistId, PlaylistLibrary, Track,
};
use orpheus_tests::{album_id, artist_id, track};

use crate::fakes::{Fakes, FixedCatalog, MemoryLibrary, RecordingPlayer, UrlFromId, open_session};

type Tested = Session<Fakes>;

fn air() -> MixSubject {
    MixSubject::Artist("Air".to_owned())
}

fn loved(id: &str) -> Track {
    let mut track = track(id);
    "Air".clone_into(&mut track.artist);
    track.artist_id = Some(artist_id("air"));
    track
}

fn album(id: &str) -> Album {
    Album {
        id: album_id(id),
        title: id.to_owned(),
        artist: "Air".to_owned(),
        kind: "Album".to_owned(),
        year: None,
        cover: None,
    }
}

fn page(albums: &[&str]) -> ArtistPage {
    ArtistPage {
        artist: Artist {
            id: artist_id("air"),
            name: "Air".to_owned(),
            cover: None,
        },
        album_count: None,
        tracks: Vec::new(),
        albums: albums.iter().map(|id| album(id)).collect(),
    }
}

/// A library that likes two tracks of one artist.
fn liking() -> Result<MemoryLibrary, Box<dyn Error>> {
    let mut library = MemoryLibrary::default();
    for id in ["a", "b"] {
        library.add_to_playlist(&PlaylistId::liked(), &loved(id))?;
    }
    Ok(library)
}

fn open(catalog: FixedCatalog, library: &MemoryLibrary) -> Tested {
    open_session(
        catalog,
        UrlFromId,
        &RecordingPlayer::default(),
        library.clone(),
    )
}

fn catalog(asked: &Arc<Mutex<Vec<String>>>) -> FixedCatalog {
    FixedCatalog {
        radio: vec![track("x"), track("y")],
        asked: Arc::clone(asked),
        artist: Some(page(&["moon", "talkie"])),
        ..FixedCatalog::default()
    }
}

fn day(number: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(number * 24 * 60 * 60)
}

fn titles(albums: &[Album]) -> Vec<&str> {
    albums.iter().map(|album| album.title.as_str()).collect()
}

#[test]
fn plays_a_mix_asked_once_a_day() -> Result<(), Box<dyn Error>> {
    let asked = Arc::default();
    let mut session = open(catalog(&asked), &liking()?);

    for when in [day(1), day(1)] {
        let mix = session.mix(&air(), when)?.run()?;
        session.play_mix(mix, None, when)?;
    }

    assert_eq!(Some(&Origin::Mix("Air".to_owned())), session.source());
    let seeds = asked.lock().map_err(|_| "poisoned")?;
    assert_eq!(1, seeds.iter().filter(|seed| *seed == "a").count());
    Ok(())
}

#[test]
fn shows_a_mix_without_playing_it() -> Result<(), Box<dyn Error>> {
    let mut session = open(catalog(&Arc::default()), &liking()?);

    let mix = session.mix(&air(), day(1))?.run()?;
    let tracks = session.mix_tracks(mix, day(1))?;

    assert!(!tracks.is_empty());
    assert_eq!(None, session.source());
    Ok(())
}

#[test]
fn plays_a_mix_from_the_chosen_track() -> Result<(), Box<dyn Error>> {
    let mut session = open(catalog(&Arc::default()), &liking()?);
    let mix = session.mix(&air(), day(1))?.run()?;
    let tracks = session.mix_tracks(mix.clone(), day(1))?;
    let chosen = tracks.last().ok_or("empty mix")?;

    session.play_mix(mix, Some(chosen.id()), day(1))?;

    let now = session.queue().current().map(|track| track.id().clone());
    assert_eq!(Some(chosen.id().clone()), now);
    Ok(())
}

#[test]
fn keeps_a_mix_as_one_playlist() -> Result<(), Box<dyn Error>> {
    let mut session = open(catalog(&Arc::default()), &liking()?);
    let mix = session.mix(&air(), day(1))?.run()?;

    let kept = session.keep_mix(mix.clone(), "Mix Air", day(1))?;
    session.rename_playlist(&kept, "Evening")?;
    let again = session.keep_mix(mix.clone(), "Mix Air", day(1))?;

    assert_eq!(kept, again);
    let shown = session.mix_tracks(mix, day(1))?;
    assert_eq!(shown, session.open_playlist(&kept)?);
    Ok(())
}

#[test]
fn offers_no_mix_for_an_artist_not_listened_to() -> Result<(), Box<dyn Error>> {
    let session = open(FixedCatalog::default(), &liking()?);

    assert!(
        session
            .mix(&MixSubject::Artist("Justice".to_owned()), day(1))
            .is_err()
    );
    Ok(())
}

#[test]
fn shows_the_kept_albums_while_it_asks_for_them_again() -> Result<(), Box<dyn Error>> {
    let library = liking()?;
    let mut session = open(catalog(&Arc::default()), &library);

    let first = session.suggested_albums(day(1))?;
    assert!(first.albums.is_empty());
    let refresh = first.refresh.ok_or("nothing is kept yet")?;
    assert!(session.suggested_albums(day(1))?.refresh.is_none());
    session.keep_album_suggestions(refresh.run())?;
    let kept = session.suggested_albums(day(2))?;
    let later = session.suggested_albums(day(20))?;

    assert_eq!(vec!["moon", "talkie"], titles(&kept.albums));
    assert!(kept.refresh.is_none());
    assert_eq!(vec!["moon", "talkie"], titles(&later.albums));
    assert!(later.refresh.is_some());
    Ok(())
}

#[test]
fn keeps_the_albums_when_their_pages_cannot_be_had() -> Result<(), Box<dyn Error>> {
    let library = liking()?;
    let mut session = open(catalog(&Arc::default()), &library);
    let refresh = session.suggested_albums(day(1))?.refresh;
    session.keep_album_suggestions(refresh.and_then(AlbumRefresh::run))?;
    let mut offline = open(FixedCatalog::default(), &library);

    let refresh = offline.suggested_albums(day(20))?.refresh;
    offline.keep_album_suggestions(refresh.and_then(AlbumRefresh::run))?;

    let shelf = offline.suggested_albums(day(20))?;
    assert_eq!(vec!["moon", "talkie"], titles(&shelf.albums));
    Ok(())
}

#[test]
fn drops_an_album_saved_since() -> Result<(), Box<dyn Error>> {
    let mut library = liking()?;
    let mut session = open(catalog(&Arc::default()), &library);
    let refresh = session.suggested_albums(day(1))?.refresh;
    session.keep_album_suggestions(refresh.and_then(AlbumRefresh::run))?;

    library.save_album(&album("moon"))?;

    let shelf = session.suggested_albums(day(1))?;
    assert_eq!(vec!["talkie"], titles(&shelf.albums));
    Ok(())
}

#[test]
fn suggests_nothing_offline() -> Result<(), Box<dyn Error>> {
    let mut session = open(catalog(&Arc::default()), &liking()?);

    session.set_online(false)?;

    assert!(session.suggested_mixes(day(1))?.mixes.is_empty());
    assert!(session.suggested_albums(day(1))?.refresh.is_none());
    Ok(())
}

#[test]
fn queues_and_likes_a_track_of_the_mix_shown() -> Result<(), Box<dyn Error>> {
    let mut session = open(catalog(&Arc::default()), &liking()?);
    let mix = session.mix(&air(), day(1))?.run()?;
    let tracks = session.mix_tracks(mix, day(1))?;
    let shown = tracks.first().ok_or("empty mix")?;

    session.like(shown.id())?;
    session.add_track(shown.id())?;

    assert_eq!(Some(shown.id()), session.queue().current().map(Track::id));
    Ok(())
}

#[test]
fn keeps_a_mix_again_once_its_playlist_is_deleted() -> Result<(), Box<dyn Error>> {
    let library = liking()?;
    let mut session = open(catalog(&Arc::default()), &library);
    let mix = session.mix(&air(), day(1))?.run()?;
    let kept = session.keep_mix(mix.clone(), "Mix Air", day(1))?;

    session.delete_playlist(&kept)?;
    session.keep_mix(mix, "Mix Air", day(1))?;

    let tied = library.playlists()?.into_iter();
    assert_eq!(1, tied.filter(|playlist| playlist.mix.is_some()).count());
    Ok(())
}

#[test]
fn offers_and_plays_the_mix_of_a_genre_once_found() -> Result<(), Box<dyn Error>> {
    let asked = Arc::default();
    let genre = GenrePlaylist {
        id: "RD1".to_owned(),
        title: "Hard Rock".to_owned(),
        artists: ["air", "kiss", "queen"].map(str::to_owned).to_vec(),
    };
    let found = FixedCatalog {
        genres: vec![genre],
        genre_tracks: vec![track("x")],
        ..catalog(&asked)
    };
    let mut session = open(found, &liking()?);

    let first = session.suggested_mixes(day(1))?;
    let refresh = first.refresh.ok_or("nothing is kept yet")?;
    session.keep_genre_suggestions(refresh.run())?;
    let shelf = session.suggested_mixes(day(1))?;
    let rock = shelf.mixes.last().ok_or("no mix")?.subject.clone();
    let mix = session.mix(&rock, day(1))?.run()?;
    session.play_mix(mix, None, day(1))?;

    assert_eq!(MixSubject::Genre("Hard Rock".to_owned()), rock);
    assert!(shelf.refresh.is_none());
    assert_eq!(Some(&Origin::Mix("Hard Rock".to_owned())), session.source());
    Ok(())
}

#[test]
fn applies_the_tastes_to_a_mix() -> Result<(), Box<dyn Error>> {
    let mut library = liking()?;
    for _ in 0..2 {
        let mut skipped = Listen::new(track("skipped"));
        skipped.heard_at(Duration::from_secs(3));
        library.record(&skipped)?;
    }
    let found = FixedCatalog {
        radio: vec![track("skipped"), track("plain"), loved("a")],
        ..FixedCatalog::default()
    };
    let mut session = open(found, &library);

    let mix = session.mix(&air(), day(1))?.run()?;
    let tracks = session.mix_tracks(mix, day(1))?;

    let ids: Vec<_> = tracks.iter().map(Track::id).collect();
    assert_eq!(vec![loved("a").id(), track("plain").id()], ids);
    Ok(())
}

#[test]
fn refuses_to_keep_a_mix_with_nothing_to_play() -> Result<(), Box<dyn Error>> {
    let library = liking()?;
    let mut session = open(FixedCatalog::default(), &library);
    let mix = session.mix(&air(), day(1))?.run()?;

    let kept = session.keep_mix(mix, "Mix Air", day(1));

    assert!(matches!(kept, Err(SessionError::EmptyMix)));
    assert!(library.playlists()?.iter().all(|list| list.mix.is_none()));
    Ok(())
}

#[test]
fn keeps_the_genres_when_they_cannot_be_looked_through() -> Result<(), Box<dyn Error>> {
    let library = liking()?;
    let genre = GenrePlaylist {
        id: "RD1".to_owned(),
        title: "Hard Rock".to_owned(),
        artists: ["air", "kiss", "queen"].map(str::to_owned).to_vec(),
    };
    let found = FixedCatalog {
        genres: vec![genre],
        ..catalog(&Arc::default())
    };
    let mut session = open(found, &library);
    let refresh = session.suggested_mixes(day(1))?.refresh;
    session.keep_genre_suggestions(refresh.and_then(GenreRefresh::run))?;
    let down = FixedCatalog {
        genres_down: true,
        ..FixedCatalog::default()
    };
    let mut offline = open(down, &library);

    let refresh = offline.suggested_mixes(day(20))?.refresh;
    offline.keep_genre_suggestions(refresh.and_then(GenreRefresh::run))?;

    let shelf = offline.suggested_mixes(day(20))?;
    let rock = MixSubject::Genre("Hard Rock".to_owned());
    assert_eq!(Some(&rock), shelf.mixes.last().map(|mix| &mix.subject));
    Ok(())
}

fn by(id: &str, artist: &str) -> Track {
    let mut track = track(id);
    artist.clone_into(&mut track.artist);
    track.artist_id = Some(artist_id(artist));
    track
}

#[test]
fn does_not_look_through_the_genres_again_for_a_minor_artist() -> Result<(), Box<dyn Error>> {
    let mut library = MemoryLibrary::default();
    for artist in ["a", "b", "c", "d", "e"] {
        for number in 0..2 {
            library.add_to_playlist(
                &PlaylistId::liked(),
                &by(&format!("{artist}{number}"), artist),
            )?;
        }
    }
    let mut session = open(FixedCatalog::default(), &library);
    let refresh = session.suggested_mixes(day(1))?.refresh;
    session.keep_genre_suggestions(refresh.ok_or("nothing is kept yet")?.run())?;

    library.add_to_playlist(&PlaylistId::liked(), &by("minor", "f"))?;

    assert!(session.suggested_mixes(day(1))?.refresh.is_none());
    Ok(())
}
