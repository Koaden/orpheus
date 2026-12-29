use std::time::Duration;

use orpheus_domain::{
    LyricLine, Lyrics, LyricsCandidate, PlainLyrics, SongName, SyncedLyrics, Track, Version,
};
use orpheus_tests::track;

fn line(milliseconds: u64, text: &str) -> LyricLine {
    LyricLine {
        at: Duration::from_millis(milliseconds),
        text: text.into(),
    }
}

fn synced(lrc: &str) -> SyncedLyrics {
    SyncedLyrics::parse(lrc).expect("a test writes its lyrics")
}

fn seconds(seconds: u64) -> Option<Duration> {
    Some(Duration::from_secs(seconds))
}

fn lasting(title: &str, length: Option<Duration>) -> Track {
    let mut asked = track("a");
    asked.title = title.into();
    asked.duration = length;
    asked
}

fn candidate(length: u64, lrc: &str, words: &str) -> LyricsCandidate {
    LyricsCandidate {
        version: Version::default(),
        duration: seconds(length),
        synced: SyncedLyrics::parse(lrc),
        plain: PlainLyrics::new(words),
        instrumental: false,
        same_recording: false,
    }
}

fn words(text: &str) -> Option<Lyrics> {
    PlainLyrics::new(text).map(Lyrics::Plain)
}

#[test]
fn reads_timed_lines_in_the_order_they_are_sung() {
    let lrc = "[ar: Someone]\n[00:12.50] second\n[00:01.00][01:02.345] chorus\n[00:20]\nloose";

    let expected = [
        line(1_000, "chorus"),
        line(12_500, "second"),
        line(20_000, ""),
        line(62_345, "chorus"),
    ];
    assert_eq!(expected, synced(lrc).lines());
}

#[test]
fn has_no_synced_lyrics_without_timed_words() {
    assert_eq!(None, SyncedLyrics::parse("just words"));
    assert_eq!(None, SyncedLyrics::parse("[00:01.00]\n[00:05.00]  "));
}

#[test]
fn has_no_plain_lyrics_in_a_blank_text() {
    assert_eq!(None, PlainLyrics::new(" \n "));
}

#[test]
fn follows_the_line_being_sung() {
    let lyrics = synced("[00:10.00] one\n[00:20.00] two");

    assert_eq!(None, lyrics.line_at(Duration::from_secs(9)));
    assert_eq!(Some(0), lyrics.line_at(Duration::from_secs(10)));
    assert_eq!(Some(1), lyrics.line_at(Duration::from_secs(90)));
}

#[test]
fn takes_the_timing_of_the_song_closest_in_length() {
    let candidates = vec![
        candidate(202, "[00:02.00] near", "near"),
        candidate(200, "[00:01.00] same", "same"),
    ];

    let chosen = Lyrics::choose(&lasting("Song", seconds(200)), candidates);

    assert_eq!(Some(Lyrics::Synced(synced("[00:01.00] same"))), chosen);
}

#[test]
fn keeps_only_the_words_of_a_song_of_another_length() {
    let candidates = vec![candidate(260, "[00:01.00] live", "live words")];

    let chosen = Lyrics::choose(&lasting("Song", seconds(200)), candidates);

    assert_eq!(words("live words"), chosen);
}

#[test]
fn does_not_trust_timing_for_a_track_of_unknown_length() {
    let candidates = vec![candidate(200, "[00:01.00] one", "one")];

    assert_eq!(
        words("one"),
        Lyrics::choose(&lasting("Song", None), candidates)
    );
}

#[test]
fn trusts_the_timing_attached_to_the_recording_itself() {
    let attached = LyricsCandidate {
        synced: Some(synced("[00:01.00] one")),
        same_recording: true,
        ..LyricsCandidate::default()
    };

    let chosen = Lyrics::choose(&lasting("Song", None), vec![attached]);

    assert_eq!(Some(Lyrics::Synced(synced("[00:01.00] one"))), chosen);
}

#[test]
fn ignores_an_instrumental_of_another_length() {
    let instrumental = LyricsCandidate {
        duration: seconds(320),
        instrumental: true,
        ..LyricsCandidate::default()
    };

    let chosen = Lyrics::choose(&lasting("Song", seconds(200)), vec![instrumental]);

    assert_eq!(None, chosen);
}

#[test]
fn reads_only_live_and_acoustic_from_the_name_of_an_album() {
    assert_eq!(
        Version::default(),
        Version::on_album("Song", "The Remix Covers")
    );
}

#[test]
fn tells_an_instrumental_of_the_same_length() {
    let instrumental = LyricsCandidate {
        duration: seconds(200),
        instrumental: true,
        ..LyricsCandidate::default()
    };
    let candidates = vec![instrumental, candidate(320, "", "sung elsewhere")];

    let chosen = Lyrics::choose(&lasting("Song", seconds(200)), candidates);

    assert_eq!(Some(Lyrics::Instrumental), chosen);
}

#[test]
fn finds_nothing_without_candidates() {
    assert_eq!(
        None,
        Lyrics::choose(&lasting("Song", seconds(200)), Vec::new())
    );
}

#[test]
fn does_not_trust_the_timing_of_the_original_for_a_live_version() {
    let candidates = vec![candidate(200, "[00:01.00] studio", "studio words")];

    let chosen = Lyrics::choose(&lasting("Song (Live at Wembley)", seconds(200)), candidates);

    assert_eq!(words("studio words"), chosen);
}

#[test]
fn takes_the_timing_of_the_same_version() {
    let live = LyricsCandidate {
        version: Version::on_album("Song", "Live at Wembley"),
        ..candidate(200, "[00:03.00] live", "live")
    };
    let candidates = vec![candidate(200, "[00:01.00] studio", "studio"), live];

    let chosen = Lyrics::choose(&lasting("Song - Live", seconds(200)), candidates);

    assert_eq!(Some(Lyrics::Synced(synced("[00:03.00] live"))), chosen);
}

#[test]
fn reads_the_version_in_what_a_title_adds_to_the_name() {
    let live = Version::of("Song (Live)");

    assert_eq!(live, Version::of("Song - Live at Wembley"));
    assert_eq!(live, Version::of("Song live at Wembley"));
    assert_eq!(Version::default(), Version::of("Artist - Live and Let Die"));
    assert_eq!(Version::default(), Version::of("Song - Remastered 2011"));
    assert_eq!(Version::default(), Version::of("Song (Official Video)"));
    assert_ne!(Version::default(), Version::of("Song [Acoustic]"));
    assert_ne!(Version::default(), Version::of("Song (sped up)"));
}

#[test]
fn looks_a_video_up_by_the_song_it_names() {
    let mut video = lasting("Queen - Song (Official Video)", None);
    video.artist = "Some channel".into();

    let names = SongName::of(&video);

    let named = |title: &str, artist: &str| SongName {
        title: title.into(),
        artist: artist.into(),
    };
    assert!(names.contains(&named("Song", "Queen")));
}

#[test]
fn looks_a_song_up_without_what_was_added_to_its_title() {
    let asked = lasting("Song - Remastered 2011", None);

    let titles: Vec<String> = SongName::of(&asked).into_iter().map(|n| n.title).collect();

    assert_eq!(vec!["Song - Remastered 2011", "Song"], titles);
}
