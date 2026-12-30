use std::time::Duration;

use orpheus_application::FollowedLyrics;
use orpheus_domain::SyncedLyrics;
use orpheus_tests::track;

fn lines() -> SyncedLyrics {
    SyncedLyrics::parse("[00:01.00] one").expect("a test writes its lyrics")
}

#[test]
fn tells_no_line_for_another_track() {
    let mut followed = FollowedLyrics::default();
    followed.ask(track("a").id());
    followed.answer(track("a").id(), &lines());

    let at = Duration::from_secs(2);

    assert_eq!(Some(0), followed.line(track("a").id(), at));
    assert_eq!(None, followed.line(track("b").id(), at));
}

#[test]
fn ignores_a_slow_answer_about_a_former_track() {
    let mut followed = FollowedLyrics::default();
    followed.ask(track("a").id());
    followed.ask(track("b").id());

    followed.answer(track("a").id(), &lines());

    assert_eq!(None, followed.line(track("b").id(), Duration::from_secs(2)));
}
