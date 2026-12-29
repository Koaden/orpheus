use std::path::PathBuf;
use std::time::Duration;
use std::{env, fs, process};

use orpheus_domain::{HistoryError, LibraryError, Listen, ListeningHistory, Volume, VolumeMemory};
use orpheus_infrastructure::SqliteLibrary;
use orpheus_tests::track;

fn database(name: &str) -> PathBuf {
    let path = env::temp_dir().join(format!("orpheus-{}-{name}.db", process::id()));
    let _ = fs::remove_file(&path);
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
