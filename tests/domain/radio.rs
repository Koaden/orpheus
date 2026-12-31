use std::collections::HashSet;
use std::time::Duration;

use orpheus_domain::{Heard, Queue, Seeds, Taste, Track, blend, pick_downloaded};
use orpheus_tests::{AlwaysFirst, album_id, track, track_id};

fn queue(tracks: Vec<Track>, start: usize) -> Queue {
    let mut queue = Queue::default();
    queue
        .load(tracks, start, &mut AlwaysFirst)
        .expect("a test starts on a track of its list");
    queue
}

fn tracks(ids: &[&str]) -> Vec<Track> {
    ids.iter().map(|id| track(id)).collect()
}

fn titles(tracks: &[Track]) -> Vec<&str> {
    tracks.iter().map(|track| track.title.as_str()).collect()
}

fn by(id: &str, artist: &str) -> Track {
    let mut track = track(id);
    artist.clone_into(&mut track.artist);
    track
}

fn heard(track: Track, seconds: u64) -> Heard {
    Heard {
        track,
        listened: Duration::from_secs(seconds),
    }
}

#[test]
fn seeds_from_the_last_track_and_two_others_chosen() {
    let seeds = Seeds::of(&queue(tracks(&["a", "b", "c", "d"]), 0), &mut AlwaysFirst);

    assert_eq!(None, seeds.album);
    assert_eq!(vec!["d", "a", "c"], titles(&seeds.tracks));
}

#[test]
fn takes_no_random_seed_from_what_the_radio_brought() {
    let mut queue = queue(tracks(&["a"]), 0);
    queue.extend_radio(tracks(&["x", "y", "z"]));

    let seeds = Seeds::of(&queue, &mut AlwaysFirst);

    assert_eq!(vec!["z", "a"], titles(&seeds.tracks));
}

#[test]
fn seeds_from_the_album_all_the_chosen_tracks_share() {
    let of_album = |id| track(id).with_album(album_id("discovery"));
    let shared = queue(vec![of_album("a"), of_album("b")], 0);
    let alone = queue(vec![of_album("a")], 0);
    let mixed = queue(vec![of_album("a"), track("b")], 0);

    let album = |queue: &Queue| Seeds::of(queue, &mut AlwaysFirst).album;

    assert_eq!(Some(album_id("discovery")), album(&shared));
    assert_eq!(None, album(&alone));
    assert_eq!(None, album(&mixed));
}

#[test]
fn blends_one_track_of_each_radio_in_turn_each_once() {
    let mixes = vec![tracks(&["a", "b", "c"]), tracks(&["a", "d"])];
    let left_out = HashSet::from([track_id("b")]);

    assert_eq!(vec!["a", "d", "c"], titles(&blend(mixes, &left_out)));
}

#[test]
fn blends_twenty_five_tracks_at_most() {
    let mix = (0..40).map(|number| track(&number.to_string())).collect();

    assert_eq!(25, blend(vec![mix], &HashSet::new()).len());
}

#[test]
fn rejects_a_track_skipped_twice_unless_liked() {
    let listens = [
        heard(track("once"), 5),
        heard(track("twice"), 5),
        heard(track("twice"), 29),
        heard(track("liked"), 5),
        heard(track("liked"), 5),
    ];

    let taste = Taste::new(&tracks(&["liked"]), &listens);

    assert_eq!(&HashSet::from([track_id("twice")]), taste.rejected());
}

#[test]
fn does_not_count_a_very_short_track_as_skipped() {
    let mut short = track("short");
    short.duration = Some(Duration::from_secs(20));
    let listens = [heard(short.clone(), 20), heard(short, 20)];

    assert!(Taste::new(&[], &listens).rejected().is_empty());
}

#[test]
fn moves_up_what_is_liked_then_the_favourite_artists() {
    let played = heard(by("old", "Often"), 200);
    let taste = Taste::new(
        &[by("liked", "Liked")],
        &[played.clone(), played.clone(), played],
    );
    let mut mix = vec![
        by("a", "Nobody"),
        by("b", "often"),
        by("c", "Liked"),
        by("liked", "Liked"),
    ];

    taste.prefer(&mut mix);

    assert_eq!(vec!["liked", "b", "c", "a"], titles(&mix));
}

#[test]
fn picks_downloads_of_the_artists_of_the_queue_first() {
    let queue = queue(vec![by("a", "Mine")], 0);
    let downloads = vec![by("a", "Mine"), by("x", "Other"), by("b", "Mine")];
    let left_out = HashSet::from([track_id("a")]);

    let picked = pick_downloaded(downloads, &queue, &left_out, &mut AlwaysFirst);

    assert_eq!(vec!["b", "x"], titles(&picked));
}
