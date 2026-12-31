use std::path::PathBuf;
use std::time::{Duration, UNIX_EPOCH};
use std::{env, fs, process};

use orpheus_domain::{
    Album, AlbumSuggestions, Artist, CollectionLibrary, Credit, DownloadLibrary, Heard,
    HistoryError, KeptMix, LibraryError, Listen, ListeningHistory, Lyrics, LyricsLibrary, MixLink,
    MixSubject, PlainLyrics, PlayLog, Played, PlaylistArt, PlaylistId, PlaylistLibrary,
    PlaylistName, PlaylistPicture, QueueSnapshot, ResumeMemory, ResumePoint, SearchLog, SearchPick,
    SuggestionCache, SyncedLyrics, Volume, VolumeMemory,
};
use orpheus_infrastructure::SqliteLibrary;
use orpheus_tests::{album_id, artist_id, playlist_id, track, track_id};

fn database(name: &str) -> PathBuf {
    let path = env::temp_dir().join(format!("orpheus-{}-{name}.db", process::id()));
    fs::remove_file(&path).ok();
    path
}

fn listen(video_id: &str) -> Listen {
    let mut listen = Listen::new(track(video_id));
    listen.heard_at(Duration::from_secs(3));
    listen
}

#[test]
fn keeps_the_recent_tracks_once_each_between_launches() -> Result<(), HistoryError> {
    let path = database("recent");
    let mut history = SqliteLibrary::open(&path)?;
    for video_id in ["a", "b", "c", "a"] {
        history.record(&listen(video_id))?;
    }
    drop(history);

    let history = SqliteLibrary::open(&path)?;

    assert_eq!(vec![track("a"), track("c")], history.recent_tracks(2)?);
    Ok(())
}

#[test]
fn keeps_who_made_a_track_between_launches() -> Result<(), HistoryError> {
    let path = database("credits");
    let credit = |name: &str, id: Option<&str>| Credit {
        name: name.into(),
        artist_id: id.map(artist_id),
    };
    let made = track("a").with_credits(vec![credit("Mika", Some("mika")), credit("Guest", None)]);
    let mut listen = Listen::new(made.clone());
    listen.heard_at(Duration::from_secs(3));
    SqliteLibrary::open(&path)?.record(&listen)?;

    let history = SqliteLibrary::open(&path)?;

    assert_eq!(vec![made], history.recent_tracks(1)?);
    Ok(())
}

#[test]
fn records_on_opening_the_listen_a_killed_app_held() -> Result<(), HistoryError> {
    let path = database("held");
    let mut history = SqliteLibrary::open(&path)?;
    history.hold(&listen("a"))?;
    assert!(history.recent_tracks(5)?.is_empty());
    drop(history);

    let history = SqliteLibrary::open(&path)?;

    assert_eq!(vec![track("a")], history.recent_tracks(5)?);
    Ok(())
}

#[test]
fn keeps_the_chosen_volume_between_launches() -> Result<(), LibraryError> {
    let path = database("volume");
    let open = || SqliteLibrary::open(&path).map_err(|error| LibraryError(error.0));
    assert_eq!(None, open()?.remembered_volume()?);

    open()?.remember_volume(Volume::new(40))?;

    assert_eq!(Some(Volume::new(40)), open()?.remembered_volume()?);
    Ok(())
}

#[test]
fn keeps_where_the_listening_was_left_between_launches() -> Result<(), LibraryError> {
    let path = database("resume");
    let open = || SqliteLibrary::open(&path).map_err(|error| LibraryError(error.0));
    assert_eq!(None, open()?.remembered_resume_point()?);
    let point = ResumePoint::new(track("a"), Duration::from_secs(40));

    open()?.remember_resume_point(&point)?;

    assert_eq!(Some(point), open()?.remembered_resume_point()?);
    Ok(())
}

#[test]
fn keeps_the_queue_between_launches() -> Result<(), LibraryError> {
    let path = database("queue");
    let open = || SqliteLibrary::open(&path).map_err(|error| LibraryError(error.0));
    assert_eq!(None, open()?.remembered_queue()?);
    let queue = QueueSnapshot {
        tracks: vec![track("a"), track("b")],
        position: 1,
        added: vec![track("c")],
        radio: [track_id("a")].into(),
    };

    open()?.remember_queue(&queue)?;

    assert_eq!(Some(queue), open()?.remembered_queue()?);
    Ok(())
}

#[test]
fn keeps_playlists_and_their_tracks_between_launches() -> Result<(), LibraryError> {
    let path = database("playlists");
    let open = || SqliteLibrary::open(&path).map_err(|error| LibraryError(error.0));
    let name = PlaylistName::new("Evening").map_err(|error| LibraryError(error.to_string()))?;
    let evening = open()?.create_playlist(&name)?;
    open()?.add_to_playlist(&evening, &track("a"))?;
    open()?.add_to_playlist(&evening, &track("b"))?;
    open()?.add_to_playlist(&evening, &track("a"))?;
    open()?.remove_from_playlist(&evening, track("b").id())?;
    open()?.add_to_playlist(&PlaylistId::liked(), &track("b"))?;

    let library = open()?;

    assert_eq!(vec![track("a")], library.playlist_tracks(&evening)?);
    let listed = library.playlists()?;
    assert_eq!(2, listed.len());
    assert_eq!((None, 1), (listed[0].name.clone(), listed[0].size));
    assert_eq!((Some(name), 1), (listed[1].name.clone(), listed[1].size));
    Ok(())
}

#[test]
fn keeps_the_picture_of_a_playlist_between_launches() -> Result<(), Box<dyn std::error::Error>> {
    let path = database("pictures");
    let open = || SqliteLibrary::open(&path);
    let evening = open()?.create_playlist(&PlaylistName::new("Evening")?)?;
    let picture = PlaylistPicture::new("data:image/png;base64,AAAA")?;

    open()?.set_playlist_picture(&evening, Some(&picture))?;
    assert_eq!(PlaylistArt::Picture(picture), open()?.playlists()?[1].art);

    open()?.set_playlist_picture(&evening, None)?;
    assert_eq!(PlaylistArt::Blank, open()?.playlists()?[1].art);
    Ok(())
}

#[test]
fn keeps_a_playlist_tied_to_its_mix_until_deleted() -> Result<(), Box<dyn std::error::Error>> {
    let path = database("mix-links");
    let open = || SqliteLibrary::open(&path);
    let kept = open()?.create_playlist(&PlaylistName::new("Mix Air")?)?;
    let mix = MixLink {
        subject: MixSubject::Artist("Air".into()),
        cover: Some("seed.jpg".to_owned()),
    };

    open()?.set_playlist_mix(&kept, &mix)?;
    let listed = open()?.playlists()?.remove(1);
    assert_eq!(Some(mix), listed.mix);
    assert_eq!(PlaylistArt::Cover("seed.jpg".to_owned()), listed.art);

    open()?.delete_playlist(&kept)?;
    assert_eq!(1, open()?.playlists()?.len());
    Ok(())
}

#[test]
fn keeps_downloads_as_long_as_their_file_is_there() -> Result<(), Box<dyn std::error::Error>> {
    let path = database("downloads");
    let file = path.with_extension("webm");
    std::fs::write(&file, "audio")?;
    let mut library = SqliteLibrary::open(&path)?;
    library.keep_download(&track("a"), &file)?;
    assert_eq!(
        Some(file.clone()),
        library.downloaded_file(track("a").id())?
    );
    assert_eq!(vec![track("a")], library.downloads()?);

    std::fs::remove_file(&file)?;
    assert_eq!(None, library.downloaded_file(track("a").id())?);
    library.forget_download(track("a").id())?;

    assert!(library.downloads()?.is_empty());
    Ok(())
}

#[test]
fn keeps_the_followed_artists_between_launches() -> Result<(), LibraryError> {
    let path = database("collection");
    let open = || SqliteLibrary::open(&path).map_err(|error| LibraryError(error.0));
    let artist = |id: &str| Artist {
        id: artist_id(id),
        name: id.into(),
        cover: None,
    };
    let mut library = open()?;
    library.follow_artist(&artist("first"))?;
    library.follow_artist(&artist("second"))?;
    library.follow_artist(&artist("gone"))?;
    library.unfollow_artist(&artist_id("gone"))?;
    drop(library);

    let kept = open()?.followed_artists()?;

    assert_eq!(vec![artist("second"), artist("first")], kept);
    Ok(())
}

#[test]
fn keeps_the_order_name_and_shuffle_of_a_playlist() -> Result<(), Box<dyn std::error::Error>> {
    let path = database("reorder");
    let open = || SqliteLibrary::open(&path);
    let evening = open()?.create_playlist(&PlaylistName::new("Evening")?)?;
    for id in ["a", "b", "c"] {
        open()?.add_to_playlist(&evening, &track(id))?;
    }

    open()?.move_in_playlist(&evening, track("c").id(), 0)?;
    open()?.rename_playlist(&evening, &PlaylistName::new("Night")?)?;
    open()?.set_playlist_shuffle(&evening, true)?;

    let kept = open()?.playlist_tracks(&evening)?;
    assert_eq!(vec![track("c"), track("a"), track("b")], kept);
    let listed = &open()?.playlists()?;
    assert_eq!(Some(PlaylistName::new("Night")?), listed[1].name.clone());
    assert_eq!((false, true), (listed[0].shuffled, listed[1].shuffled));
    Ok(())
}

#[test]
fn keeps_lyrics_between_launches_until_forgotten() -> Result<(), Box<dyn std::error::Error>> {
    let path = database("lyrics");
    let synced = SyncedLyrics::parse("[00:01.50] one\n[00:04.00]").map(Lyrics::Synced);
    let plain = PlainLyrics::new("one\n\ntwo").map(Lyrics::Plain);
    let kept = [
        ("a", synced),
        ("b", plain),
        ("c", Some(Lyrics::Instrumental)),
    ];
    let mut library = SqliteLibrary::open(&path)?;
    for (video_id, lyrics) in &kept {
        let lyrics = lyrics.as_ref().ok_or("a test writes its lyrics")?;
        library.keep_lyrics(&track_id(video_id), lyrics)?;
    }
    drop(library);

    let mut library = SqliteLibrary::open(&path)?;

    for (video_id, lyrics) in kept {
        assert_eq!(lyrics, library.lyrics(&track_id(video_id))?);
    }
    library.forget_lyrics(&track_id("a"))?;
    assert_eq!(None, library.lyrics(&track_id("a"))?);
    Ok(())
}

#[test]
fn keeps_what_was_played_once_each_between_launches() -> Result<(), LibraryError> {
    let path = database("played");
    let liked = Played::Playlist(PlaylistId::liked());
    let album = Played::Album(Album {
        id: album_id("album-1"),
        title: "Record".into(),
        artist: "Artist".into(),
        kind: "Album".into(),
        year: Some("2020".into()),
        cover: Some("cover.jpg".into()),
    });
    let other = Played::Playlist(playlist_id("other"));
    let mut log = SqliteLibrary::open(&path).expect("the database opens");
    for played in [&liked, &album, &other, &liked] {
        log.log_played(played)?;
    }
    drop(log);

    let log = SqliteLibrary::open(&path).expect("the database opens");

    assert_eq!(vec![liked, other, album], log.played()?);
    Ok(())
}

#[test]
fn keeps_what_was_picked_from_searches_once_each_between_launches() -> Result<(), LibraryError> {
    let path = database("picked");
    let song = SearchPick::Track(track("a"));
    let artist = SearchPick::Artist(Artist {
        id: artist_id("artist-1"),
        name: "Artist".into(),
        cover: None,
    });
    let album = SearchPick::Album(Album {
        id: album_id("album-1"),
        title: "Record".into(),
        artist: "Artist".into(),
        kind: "Album".into(),
        year: None,
        cover: Some("cover.jpg".into()),
    });
    let mut log = SqliteLibrary::open(&path).expect("the database opens");
    for pick in [&song, &artist, &album, &song] {
        log.log_picked(pick)?;
    }
    drop(log);

    let log = SqliteLibrary::open(&path).expect("the database opens");

    assert_eq!(vec![song, album, artist], log.picked()?);
    Ok(())
}

#[test]
fn lists_every_listen_most_recent_first() -> Result<(), HistoryError> {
    let mut history = SqliteLibrary::open(&database("listens"))?;
    for video_id in ["a", "b", "a"] {
        history.record(&listen(video_id))?;
    }

    let heard = |video_id| Heard {
        track: track(video_id),
        listened: Duration::from_secs(3),
    };
    assert_eq!(vec![heard("a"), heard("b")], history.listens(2)?);
    Ok(())
}

#[test]
fn keeps_the_suggestions_between_launches() -> Result<(), Box<dyn std::error::Error>> {
    let path = database("suggestions");
    let made_at = UNIX_EPOCH + Duration::from_secs(1_000);
    let albums = AlbumSuggestions {
        artists: vec![artist_id("air")],
        made_at,
        albums: vec![Album {
            id: album_id("moon"),
            title: "Moon Safari".into(),
            artist: "Air".into(),
            kind: "Album".into(),
            year: None,
            cover: None,
        }],
    };
    let mixes = [KeptMix {
        seed_cover: Some("seed.jpg".into()),
        subject: MixSubject::Artist("Air".into()),
        made_at,
        tracks: vec![track("a")],
    }];
    let mut library = SqliteLibrary::open(&path)?;
    library.keep_album_suggestions(&albums)?;
    library.keep_mixes(&mixes)?;
    drop(library);

    let library = SqliteLibrary::open(&path)?;

    assert_eq!(Some(albums), library.album_suggestions()?);
    assert_eq!(mixes.to_vec(), library.mixes()?);
    Ok(())
}
