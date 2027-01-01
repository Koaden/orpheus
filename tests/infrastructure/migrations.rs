use std::path::PathBuf;
use std::{env, fs, process};

use orpheus_domain::{LibraryError, ListeningHistory, Volume, VolumeMemory};
use orpheus_infrastructure::SqliteLibrary;
use rusqlite::Connection;

/// What the first app to keep a history left: version 1, and fewer tables than today.
const FIRST_SCHEMA: &str = r#"
    CREATE TABLE device (id TEXT NOT NULL);
    INSERT INTO device VALUES ('phone');
    CREATE TABLE events (
        device TEXT NOT NULL, seq INTEGER NOT NULL, at INTEGER NOT NULL,
        kind TEXT NOT NULL, payload TEXT NOT NULL, PRIMARY KEY (device, seq)
    );
    CREATE TABLE held (
        one INTEGER PRIMARY KEY CHECK (one = 1), at INTEGER NOT NULL, payload TEXT NOT NULL
    );
    INSERT INTO events VALUES ('phone', 1, 0, 'listened',
        '{"video_id":"a","title":"a","artist":"artist","seconds":null,"listened_ms":3000}');
    PRAGMA user_version = 1;
"#;

fn database(name: &str) -> PathBuf {
    let path = env::temp_dir().join(format!("orpheus-{}-{name}.db", process::id()));
    for file in [path.clone(), path.with_extension("v1.bak")] {
        fs::remove_file(file).ok();
    }
    path
}

fn open(path: &std::path::Path) -> Result<SqliteLibrary, LibraryError> {
    SqliteLibrary::open(path).map_err(|error| LibraryError(error.0))
}

#[test]
fn brings_an_old_database_up_to_date_without_losing_anything()
-> Result<(), Box<dyn std::error::Error>> {
    let path = database("old");
    Connection::open(&path)?.execute_batch(FIRST_SCHEMA)?;

    let mut library = open(&path)?;

    assert_eq!(1, library.recent_tracks(5)?.len());
    library.remember_volume(Volume::new(40))?;
    assert_eq!(Some(Volume::new(40)), library.remembered_volume()?);
    Ok(())
}

#[test]
fn keeps_the_order_of_old_events_even_where_the_clock_went_back()
-> Result<(), Box<dyn std::error::Error>> {
    let path = database("clock");
    let old = Connection::open(&path)?;
    old.execute_batch(FIRST_SCHEMA)?;
    old.execute_batch(
        r#"UPDATE events SET at = 500;
        INSERT INTO events VALUES ('phone', 2, 100, 'listened',
            '{"video_id":"b","title":"b","artist":"artist","seconds":null,"listened_ms":3000}');"#,
    )?;
    drop(old);

    let library = open(&path)?;

    let recent = library.recent_tracks(5)?;
    let titles: Vec<_> = recent.iter().map(|track| track.title.as_str()).collect();
    assert_eq!(vec!["b", "a"], titles);
    Ok(())
}

#[test]
fn copies_a_database_aside_before_migrating_it() -> Result<(), Box<dyn std::error::Error>> {
    let path = database("copied");
    Connection::open(&path)?.execute_batch(FIRST_SCHEMA)?;

    open(&path)?;

    let copy = Connection::open(path.with_extension("v1.bak"))?;
    let version: u32 = copy.pragma_query_value(None, "user_version", |row| row.get(0))?;
    assert_eq!(1, version);
    Ok(())
}

#[test]
fn copies_nothing_of_a_database_it_has_just_created() -> Result<(), LibraryError> {
    let path = database("new");

    open(&path)?;
    open(&path)?;

    assert!(!path.with_extension("v1.bak").exists());
    assert!(!path.with_extension("v2.bak").exists());
    Ok(())
}

#[test]
fn refuses_a_database_from_a_newer_app() -> Result<(), Box<dyn std::error::Error>> {
    let path = database("newer");
    Connection::open(&path)?.execute_batch("PRAGMA user_version = 99;")?;

    let opened = SqliteLibrary::open(&path);

    assert!(opened.is_err());
    Ok(())
}
