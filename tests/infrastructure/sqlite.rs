use std::path::PathBuf;
use std::time::Duration;
use std::{env, fs, process};

use orpheus_domain::{HistoryError, Listen, ListeningHistory};
use orpheus_infrastructure::SqliteListeningHistory;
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
    let mut history = SqliteListeningHistory::open(&path)?;
    for video_id in ["a", "b", "c", "a"] {
        history.record(&listen(video_id))?;
    }
    drop(history);

    let history = SqliteListeningHistory::open(&path)?;

    assert_eq!(vec![track("a"), track("c")], history.recent_tracks(2)?);
    Ok(())
}

#[test]
fn records_on_opening_the_listen_a_killed_app_held() -> Result<(), HistoryError> {
    let path = database("held");
    let mut history = SqliteListeningHistory::open(&path)?;
    history.hold(&listen("a"))?;
    assert!(history.recent_tracks(5)?.is_empty());
    drop(history);

    let history = SqliteListeningHistory::open(&path)?;

    assert_eq!(vec![track("a")], history.recent_tracks(5)?);
    Ok(())
}
