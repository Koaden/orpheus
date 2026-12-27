use std::time::Duration;

use orpheus_cli::display::describe;
use orpheus_domain::{Source, Track};

#[test]
fn shows_the_duration_in_minutes_and_seconds() {
    let source = Source::YouTube {
        video_id: "abc".into(),
    };
    let track = Track::new("Song", "Band", Some(Duration::from_secs(61)), source);

    assert_eq!("Band - Song  (1:01)", describe(&track));
}
