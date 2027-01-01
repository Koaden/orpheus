use std::path::PathBuf;
use std::time::Duration;
use std::{env, fs, process, thread};

use orpheus_domain::{
    Album, Artist, CollectionLibrary, DeviceId, DeviceKind, DeviceRegistry, Event, EventLog,
    LibraryError, Listen, ListeningHistory, PairedDevice, PlaylistId, PlaylistLibrary,
    PlaylistName, SyncKey, VersionVector,
};
use orpheus_infrastructure::SqliteLibrary;
use orpheus_tests::{album_id, artist_id, track};

type Outcome = Result<(), Box<dyn std::error::Error>>;

fn database(name: &str) -> PathBuf {
    let path = env::temp_dir().join(format!("orpheus-{}-sync-{name}.db", process::id()));
    fs::remove_file(&path).ok();
    path
}

fn library(name: &str) -> Result<SqliteLibrary, LibraryError> {
    SqliteLibrary::open(&database(name)).map_err(|error| LibraryError(error.0))
}

/// Gives each what the other lacks.
fn exchange(one: &mut SqliteLibrary, other: &mut SqliteLibrary) -> Result<(), LibraryError> {
    let to_other = one.events_beyond(&other.known()?)?;
    let to_one = other.events_beyond(&one.known()?)?;
    other.merge(&to_other)?;
    one.merge(&to_one)?;
    Ok(())
}

/// So that what follows is stamped later than what came before.
fn later() {
    thread::sleep(Duration::from_millis(3));
}

fn name(name: &str) -> Result<PlaylistName, Box<dyn std::error::Error>> {
    Ok(PlaylistName::new(name)?)
}

fn names(library: &SqliteLibrary) -> Result<Vec<String>, LibraryError> {
    let playlists = library.playlists()?;
    Ok(playlists
        .iter()
        .filter_map(|playlist| playlist.name.as_ref())
        .map(|name| name.as_str().to_owned())
        .collect())
}

fn listen(video_id: &str) -> Listen {
    let mut listen = Listen::new(track(video_id));
    listen.heard_at(Duration::from_secs(3));
    listen
}

#[test]
fn brings_both_devices_to_the_same_library() -> Outcome {
    let (mut pc, mut phone) = (library("pc")?, library("phone")?);
    let road = pc.create_playlist(&name("Road")?)?;
    pc.add_to_playlist(&road, &track("a"))?;
    pc.follow_artist(&Artist {
        id: artist_id("mika"),
        name: "Mika".into(),
        cover: None,
    })?;
    later();
    phone.add_to_playlist(&PlaylistId::liked(), &track("b"))?;
    phone.save_album(&Album {
        id: album_id("x"),
        title: "X".into(),
        artist: "Mika".into(),
        kind: "Album".into(),
        year: None,
        cover: None,
    })?;

    exchange(&mut pc, &mut phone)?;

    for library in [&pc, &phone] {
        assert_eq!(vec!["Road"], names(library)?);
        assert_eq!(vec![track("a")], library.playlist_tracks(&road)?);
        assert_eq!(
            vec![track("b")],
            library.playlist_tracks(&PlaylistId::liked())?
        );
        assert_eq!(1, library.followed_artists()?.len());
        assert_eq!(1, library.saved_albums()?.len());
    }
    Ok(())
}

#[test]
fn adds_nothing_when_merging_the_same_events_again() -> Outcome {
    let (mut pc, mut phone) = (library("again-pc")?, library("again-phone")?);
    pc.create_playlist(&name("Road")?)?;
    let events = pc.events_beyond(&phone.known()?)?;

    assert_eq!(1, phone.merge(&events)?.added);
    assert_eq!(0, phone.merge(&events)?.added);
    assert_eq!(vec!["Road"], names(&phone)?);
    Ok(())
}

#[test]
fn keeps_the_latest_of_two_changes_on_both_devices() -> Outcome {
    let (mut pc, mut phone) = (library("latest-pc")?, library("latest-phone")?);
    let road = pc.create_playlist(&name("Road")?)?;
    exchange(&mut pc, &mut phone)?;
    later();
    phone.rename_playlist(&road, &name("Train")?)?;
    later();
    pc.rename_playlist(&road, &name("Boat")?)?;

    exchange(&mut pc, &mut phone)?;

    assert_eq!(vec!["Boat"], names(&pc)?);
    assert_eq!(vec!["Boat"], names(&phone)?);
    Ok(())
}

#[test]
fn lets_a_deletion_win_over_a_track_added_to_the_playlist_later() -> Outcome {
    let (mut pc, mut phone) = (library("delete-pc")?, library("delete-phone")?);
    let road = pc.create_playlist(&name("Road")?)?;
    exchange(&mut pc, &mut phone)?;
    pc.delete_playlist(&road)?;
    later();
    phone.add_to_playlist(&road, &track("a"))?;

    exchange(&mut pc, &mut phone)?;

    for library in [&pc, &phone] {
        assert!(names(library)?.is_empty());
        assert!(library.playlist_tracks(&road)?.is_empty());
    }
    Ok(())
}

#[test]
fn orders_the_listens_of_both_devices_by_when_they_happened() -> Outcome {
    let (mut pc, mut phone) = (library("heard-pc")?, library("heard-phone")?);
    pc.record(&listen("a"))?;
    thread::sleep(Duration::from_millis(1100));
    phone.record(&listen("b"))?;

    exchange(&mut pc, &mut phone)?;

    assert_eq!(vec![track("b"), track("a")], pc.recent_tracks(5)?);
    assert_eq!(vec![track("b"), track("a")], phone.recent_tracks(5)?);
    Ok(())
}

#[test]
fn shows_the_other_device_the_track_under_way_without_counting_a_listen() -> Outcome {
    let (mut pc, mut phone) = (library("started-pc")?, library("started-phone")?);
    phone.record_start(&track("a"))?;

    exchange(&mut pc, &mut phone)?;

    assert_eq!(vec![track("a")], pc.recent_tracks(5)?);
    assert!(pc.listens(5)?.is_empty());
    Ok(())
}

#[test]
fn keeps_an_event_it_does_not_know_and_passes_it_on() -> Outcome {
    let mut library = library("unknown")?;
    let event = Event {
        device: DeviceId::new("newer"),
        seq: 1,
        stamp: 1000,
        kind: "playlist_folded".into(),
        payload: "{}".into(),
    };

    library.merge(std::slice::from_ref(&event))?;

    let held = library.events_beyond(&VersionVector::default())?;
    assert_eq!(vec![event], held);
    Ok(())
}

#[test]
fn keeps_the_paired_devices_between_launches() -> Outcome {
    let path = database("paired");
    let mut library = SqliteLibrary::open(&path).map_err(|error| error.0)?;
    let device = |id: &str, key: u8| PairedDevice {
        id: DeviceId::new(id),
        kind: DeviceKind::Phone,
        key: SyncKey([key; 32]),
        synced: None,
    };
    library.pair_device(&device("phone", 1))?;
    library.pair_device(&device("tablet", 2))?;
    library.pair_device(&device("phone", 3))?;
    library.forget_device(&DeviceId::new("tablet"))?;
    library.mark_synced(&DeviceId::new("phone"))?;
    drop(library);

    let library = SqliteLibrary::open(&path).map_err(|error| error.0)?;
    let paired = library.paired_devices()?;

    assert_eq!(1, paired.len());
    assert_eq!(device("phone", 3).key.0, paired[0].key.0);
    assert!(paired[0].synced.is_some());
    Ok(())
}

#[test]
fn says_the_library_did_not_change_when_only_listens_come_in() -> Outcome {
    let (mut pc, mut phone) = (library("listens-pc")?, library("listens-phone")?);
    pc.record(&listen("a"))?;
    let events = pc.events_beyond(&phone.known()?)?;

    let merged = phone.merge(&events)?;

    assert!(merged.added > 0);
    assert!(!merged.library_changed);
    Ok(())
}
