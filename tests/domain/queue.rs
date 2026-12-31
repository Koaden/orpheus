use orpheus_domain::{Queue, QueueError, QueueSnapshot, RadioNeed, Randomness, Repeat, Track};
use orpheus_tests::{AlwaysFirst, track};

fn playlist(start: usize) -> Queue {
    let mut queue = Queue::default();
    let tracks = vec![track("a"), track("b"), track("c")];
    assert_eq!(Ok(()), queue.load(tracks, start, &mut AlwaysFirst));
    queue
}

fn title(track: Option<&Track>) -> Option<&str> {
    track.map(|track| track.title.as_str())
}

fn titles(queue: &Queue) -> Vec<&str> {
    queue.tracks().map(|track| track.title.as_str()).collect()
}

#[test]
fn starts_a_playlist_at_the_chosen_track_and_follows_it() {
    let mut queue = playlist(1);

    assert_eq!(Some("b"), title(queue.current()));
    assert_eq!(Some("c"), title(queue.finish_current()));
}

#[test]
fn rejects_a_start_outside_the_playlist() {
    let error = Queue::default().load(vec![track("a")], 1, &mut AlwaysFirst);

    assert_eq!(Err(QueueError::UnknownPosition), error);
    assert_eq!(
        "there is no track at this position",
        QueueError::UnknownPosition.to_string()
    );
}

#[test]
fn asks_for_a_radio_on_the_last_track_by_default() {
    assert!(playlist(2).needs_radio());
    assert!(!playlist(0).needs_radio());
}

#[test]
fn starts_over_without_a_radio_when_repeating_all() {
    let mut queue = playlist(2);
    queue.set_repeat(Repeat::All);

    assert!(!queue.needs_radio());
    assert_eq!(Some("a"), title(queue.finish_current()));
}

#[test]
fn replays_a_repeated_track_until_the_user_skips_it() {
    let mut queue = playlist(0);
    queue.set_repeat(Repeat::One);

    assert_eq!(Some("a"), title(queue.finish_current()));
    assert_eq!(Some("b"), title(queue.skip()));
}

#[test]
fn stays_on_the_first_track_when_going_back_from_it() {
    assert_eq!(Some("a"), title(playlist(0).previous()));
}

#[test]
fn does_not_queue_a_radio_track_twice() {
    let mut queue = playlist(2);

    queue.extend_radio(vec![track("c"), track("d"), track("d")]);

    assert_eq!(vec!["a", "b", "c", "d"], titles(&queue));
}

#[test]
fn shuffles_every_other_track_after_the_current_one() {
    let mut queue = playlist(1);

    queue.set_shuffle(true, &mut AlwaysFirst);

    assert_eq!(Some("b"), title(queue.current()));
    assert_eq!(vec!["b", "c", "a"], titles(&queue));
}

#[test]
fn restores_the_playlist_order_when_shuffle_is_turned_off() {
    let mut queue = playlist(1);
    queue.set_shuffle(true, &mut AlwaysFirst);

    queue.set_shuffle(false, &mut AlwaysFirst);

    assert_eq!(vec!["a", "b", "c"], titles(&queue));
    assert_eq!(Some("b"), title(queue.current()));
}

#[test]
fn shuffles_a_playlist_loaded_after_shuffle_was_chosen() {
    let mut queue = Queue::default();
    queue.set_shuffle(true, &mut AlwaysFirst);

    let tracks = vec![track("a"), track("b"), track("c")];
    assert_eq!(Ok(()), queue.load(tracks, 1, &mut AlwaysFirst));

    assert_eq!(vec!["b", "c", "a"], titles(&queue));
}

#[test]
fn announces_the_track_that_follows() {
    let mut queue = playlist(0);
    assert_eq!(Some("b"), title(queue.upcoming()));

    queue.set_repeat(Repeat::One);

    assert_eq!(Some("a"), title(queue.upcoming()));
}

#[test]
fn needs_no_radio_while_a_track_is_repeated() {
    let mut queue = playlist(2);

    queue.set_repeat(Repeat::One);

    assert!(!queue.needs_radio());
}

#[test]
fn skipping_leads_past_the_last_track_only_when_something_follows() {
    let mut queue = playlist(2);
    assert_eq!(None, title(queue.following()));
    assert!(queue.can_skip(), "the radio is still to come");

    queue.set_repeat(Repeat::One);
    assert!(!queue.can_skip());

    queue.set_repeat(Repeat::All);
    assert_eq!(Some("a"), title(queue.following()));
    assert!(queue.can_skip());
}

#[test]
fn plays_the_tracks_added_by_hand_before_the_rest_in_the_order_added() {
    let mut queue = playlist(0);

    queue.add(track("x"));
    queue.add(track("y"));

    assert_eq!(vec!["a", "x", "y", "b", "c"], titles(&queue));
    assert_eq!(Some("x"), title(queue.upcoming()));
    assert_eq!(Some("x"), title(queue.finish_current()));
    assert_eq!(Some("y"), title(queue.finish_current()));
    assert_eq!(Some("b"), title(queue.finish_current()));
    assert_eq!(0, queue.added_count());
}

#[test]
fn keeps_the_tracks_added_by_hand_when_something_else_is_started() {
    let mut queue = playlist(0);
    queue.add(track("x"));

    assert_eq!(
        Ok(()),
        queue.load(vec![track("d"), track("e")], 0, &mut AlwaysFirst)
    );

    assert_eq!(vec!["d", "x", "e"], titles(&queue));
}

#[test]
fn leaves_the_tracks_added_by_hand_out_of_the_shuffle() {
    let mut queue = playlist(0);
    queue.add(track("x"));
    queue.add(track("y"));

    queue.set_shuffle(true, &mut AlwaysFirst);

    assert_eq!(vec!["a", "x", "y", "c", "b"], titles(&queue));
}

#[test]
fn keeps_a_played_added_track_in_place_when_shuffle_is_turned_off() {
    let mut queue = playlist(1);
    queue.set_shuffle(true, &mut AlwaysFirst);
    queue.add(track("x"));
    queue.skip();

    queue.set_shuffle(false, &mut AlwaysFirst);

    assert_eq!(vec!["a", "b", "x", "c"], titles(&queue));
    assert_eq!(Some("x"), title(queue.current()));
}

#[test]
fn asks_for_no_radio_while_an_added_track_waits() {
    let mut queue = playlist(2);

    queue.add(track("x"));

    assert!(!queue.needs_radio());
    assert_eq!(Some("x"), title(queue.skip()));
    assert!(queue.needs_radio());
}

#[test]
fn takes_out_a_track_still_to_come() {
    let mut queue = playlist(0);
    queue.add(track("d"));

    assert_eq!(Ok(()), queue.remove(2));

    assert_eq!(vec!["a", "d", "c"], titles(&queue));
    assert_eq!(Ok(()), queue.remove(1));
    assert_eq!(vec!["a", "c"], titles(&queue));
}

#[test]
fn leaves_alone_the_current_track_and_those_played() {
    let mut queue = playlist(1);

    assert_eq!(Err(QueueError::UnknownPosition), queue.remove(1));
    assert_eq!(Err(QueueError::UnknownPosition), queue.move_track(2, 0));
    assert_eq!(Err(QueueError::UnknownPosition), queue.remove(3));
}

#[test]
fn keeps_a_moved_track_in_place_once_shuffle_is_toggled() {
    let mut queue = playlist(0);

    assert_eq!(Ok(()), queue.move_track(2, 1));
    queue.set_shuffle(true, &mut AlwaysFirst);
    queue.set_shuffle(false, &mut AlwaysFirst);

    assert_eq!(vec!["a", "c", "b"], titles(&queue));
}

#[test]
fn counts_a_track_dropped_among_those_added_as_added() {
    let mut queue = playlist(0);
    queue.add(track("d"));

    assert_eq!(Ok(()), queue.move_track(3, 1));

    assert_eq!(vec!["a", "c", "d", "b"], titles(&queue));
    assert_eq!(2, queue.added_count());
}

#[test]
fn no_longer_counts_a_track_moved_past_those_added() {
    let mut queue = playlist(0);
    queue.add(track("d"));

    assert_eq!(Ok(()), queue.move_track(1, 3));

    assert_eq!(vec!["a", "b", "c", "d"], titles(&queue));
    assert_eq!(0, queue.added_count());
}

#[test]
fn starts_a_whole_shuffled_list_anywhere() {
    let mut queue = Queue::default();
    queue.set_shuffle(true, &mut AlwaysLast);

    let loaded = queue.load_whole(vec![track("a"), track("b")], &mut AlwaysLast);

    assert_eq!(Ok(()), loaded);
    assert_eq!(Some("b"), title(queue.current()));
}

struct AlwaysLast;

impl Randomness for AlwaysLast {
    fn below(&mut self, bound: usize) -> usize {
        bound - 1
    }
}

#[test]
fn skips_ahead_to_a_track_still_to_come_and_follows_from_there() {
    let mut queue = playlist(0);
    queue.add(track("d"));

    assert_eq!(Ok(()), queue.skip_to(2));

    assert_eq!(Some("b"), title(queue.current()));
    assert_eq!(Some("c"), title(queue.following()));
    assert_eq!(0, queue.added_count());
}

#[test]
fn does_not_skip_ahead_to_the_current_track_or_past_the_last_one() {
    let mut queue = playlist(1);

    assert_eq!(Err(QueueError::UnknownPosition), queue.skip_to(1));
    assert_eq!(Err(QueueError::UnknownPosition), queue.skip_to(3));
}

#[test]
fn no_longer_matches_a_snapshot_once_the_queue_has_changed() {
    let mut queue = playlist(0);
    let kept = queue.snapshot();
    assert!(queue.matches(&kept));

    queue.add(track("d"));
    assert!(!queue.matches(&kept));

    let mut queue = playlist(0);
    queue.finish_current();
    assert!(!queue.matches(&kept));
}

#[test]
fn rejects_a_snapshot_pointing_outside_its_tracks() {
    let snapshot = QueueSnapshot {
        position: 1,
        ..QueueSnapshot::of(track("a"))
    };

    let error = Queue::default().restore(snapshot);

    assert_eq!(Err(QueueError::UnknownPosition), error);
}

#[test]
fn wants_the_radio_soon_with_three_tracks_left_to_hear() {
    let mut queue = Queue::default();
    let tracks = ["a", "b", "c", "d"].map(track).to_vec();
    queue.load(tracks, 0, &mut AlwaysFirst).expect("a track");

    assert_eq!(RadioNeed::No, queue.radio_need(|_| true));
    queue.skip();
    assert_eq!(RadioNeed::Soon, queue.radio_need(|_| true));
    queue.skip();
    queue.skip();
    assert_eq!(RadioNeed::Now, queue.radio_need(|_| true));
}

#[test]
fn counts_only_what_can_be_heard_to_want_the_radio() {
    let queue = playlist(0);

    let need = queue.radio_need(|track| track.title == "a");

    assert_eq!(RadioNeed::Now, need);
}

#[test]
fn tells_the_chosen_tracks_from_those_of_the_radio() {
    let mut queue = playlist(2);
    queue.extend_radio(vec![track("d"), track("e")]);

    queue.add(track("e"));

    let chosen: Vec<_> = queue.chosen().map(|track| track.title.as_str()).collect();
    assert_eq!(vec!["a", "b", "c", "e", "e"], chosen);
}

#[test]
fn does_not_let_the_radio_bring_back_a_removed_track() {
    let mut queue = playlist(0);
    assert_eq!(Ok(()), queue.remove(2));

    queue.extend_radio(vec![track("c"), track("d")]);

    assert_eq!(vec!["a", "b", "d"], titles(&queue));
}
