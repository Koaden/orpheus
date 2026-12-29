use std::time::Duration;

use orpheus_application::LogListens;
use orpheus_domain::{HistoryError, Track};
use orpheus_tests::track;

use crate::fakes::MemoryHistory;

fn observe(
    log: &mut LogListens<MemoryHistory>,
    play: u64,
    track: &Track,
    second: u64,
) -> Result<bool, HistoryError> {
    log.observe(Some((play, track)), Some(Duration::from_secs(second)))
}

#[test]
fn records_a_listen_once_the_next_play_starts() -> Result<(), HistoryError> {
    let history = MemoryHistory::default();
    let mut log = LogListens::new(history.clone());

    observe(&mut log, 1, &track("a"), 3)?;
    assert!(history.recorded().is_empty());
    assert!(observe(&mut log, 2, &track("b"), 0)?);

    assert_eq!(vec![("youtube:a".to_owned(), 3)], history.recorded());
    Ok(())
}

#[test]
fn records_a_replayed_track_twice() -> Result<(), HistoryError> {
    let history = MemoryHistory::default();
    let mut log = LogListens::new(history.clone());

    observe(&mut log, 1, &track("a"), 3)?;
    observe(&mut log, 2, &track("a"), 2)?;
    log.observe(None, None)?;

    assert_eq!(2, history.recorded().len());
    Ok(())
}

#[test]
fn records_nothing_for_a_track_never_heard() -> Result<(), HistoryError> {
    let history = MemoryHistory::default();
    let mut log = LogListens::new(history.clone());

    observe(&mut log, 1, &track("a"), 0)?;

    assert!(!log.finish()?);
    assert!(history.recorded().is_empty());
    Ok(())
}

#[test]
fn holds_the_listen_under_way_as_soon_as_it_pauses() -> Result<(), HistoryError> {
    let history = MemoryHistory::default();
    let mut log = LogListens::new(history.clone());

    observe(&mut log, 1, &track("a"), 3)?;
    assert_eq!(None, history.held());
    observe(&mut log, 1, &track("a"), 3)?;

    assert_eq!(Some(3), history.held());
    Ok(())
}

#[test]
fn holds_the_listen_under_way_every_ten_seconds() -> Result<(), HistoryError> {
    let history = MemoryHistory::default();
    let mut log = LogListens::new(history.clone());

    for second in 1..=12 {
        observe(&mut log, 1, &track("a"), second)?;
    }

    assert_eq!(Some(10), history.held());
    Ok(())
}

#[test]
fn counts_the_track_under_way_among_the_recent_ones() -> Result<(), HistoryError> {
    let mut log = LogListens::new(MemoryHistory::default());
    observe(&mut log, 1, &track("a"), 3)?;
    observe(&mut log, 2, &track("b"), 0)?;

    assert_eq!(vec![track("a")], log.recent_tracks()?);
    assert!(observe(&mut log, 2, &track("b"), 1)?);

    assert_eq!(vec![track("b"), track("a")], log.recent_tracks()?);
    Ok(())
}
