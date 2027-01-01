use std::collections::HashSet;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use orpheus_domain::{
    Album, AlbumSuggestions, ArtistHabit, GenrePlaylist, GenreSuggestions, Heard, KeptMix,
    MixSubject, Track, habits, pick_albums, pick_genres,
};
use orpheus_tests::{album_id, artist_id, track};

fn by(id: &str, artist: &str) -> Track {
    let mut track = track(id);
    artist.clone_into(&mut track.artist);
    track
}

fn lasting(id: &str, artist: &str) -> Track {
    let mut track = by(id, artist);
    track.duration = Some(Duration::from_secs(200));
    track
}

fn heard(track: Track, seconds: u64) -> Heard {
    Heard {
        track,
        listened: Duration::from_secs(seconds),
    }
}

fn album(id: &str, kind: &str) -> Album {
    Album {
        id: album_id(id),
        title: id.to_owned(),
        artist: "Daft Punk".to_owned(),
        kind: kind.to_owned(),
        year: None,
        cover: None,
    }
}

fn day(number: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(number * 24 * 60 * 60)
}

#[test]
fn ranks_the_artists_by_what_is_liked_or_heard_to_the_end() {
    let liked = [by("a", "Air")];
    let listens = [
        heard(by("b", "Cassius"), 200),
        heard(by("b", "Cassius"), 200),
        heard(by("b", "Cassius"), 200),
        heard(by("a", "Air"), 200),
        heard(lasting("c", "Justice"), 5),
        heard(lasting("c", "Justice"), 5),
    ];

    let ranked = habits(&liked, &listens);

    let names: Vec<_> = ranked.iter().map(|habit| habit.name.as_str()).collect();
    assert_eq!(vec!["Cassius", "Air"], names);
}

#[test]
fn gives_an_artist_their_most_heard_track_and_page() {
    let mut favourite = by("b", "Air");
    favourite.artist_id = Some(artist_id("air"));
    let liked = [by("a", "Air"), favourite.clone(), favourite.clone()];

    let [habit] = &habits(&liked, &[])[..] else {
        panic!("one artist was liked");
    };

    assert_eq!(favourite, habit.favourite);
    assert_eq!(Some(artist_id("air")), habit.artist_id);
}

#[test]
fn suggests_the_albums_of_each_artist_in_turn() {
    let of_artists = vec![
        vec![album("a", "Album"), album("b", "Album")],
        vec![album("c", "Single"), album("d", "EP"), album("e", "Album")],
    ];
    let known = HashSet::from([album_id("a")]);

    let picked = pick_albums(of_artists, &known);

    let titles: Vec<_> = picked.iter().map(|album| album.title.as_str()).collect();
    assert_eq!(vec!["b", "d", "e"], titles);
}

#[test]
fn offers_the_next_album_in_place_of_one_now_known() {
    let ids: Vec<String> = (1..=10).map(|number| number.to_string()).collect();
    let kept = AlbumSuggestions {
        artists: vec![artist_id("air")],
        made_at: day(1),
        albums: ids.iter().map(|id| album(id, "Album")).collect(),
    };
    let known = HashSet::from([album_id("2")]);

    let offered = kept.offered(&known);

    let titles: Vec<_> = offered.iter().map(|album| album.title.as_str()).collect();
    assert_eq!(vec!["1", "3", "4", "5", "6", "7", "8", "9"], titles);
}

#[test]
fn asks_the_albums_again_after_a_week_or_for_other_artists() {
    let kept = AlbumSuggestions {
        artists: vec![artist_id("air"), artist_id("justice")],
        made_at: day(10),
        albums: Vec::new(),
    };
    let same = [artist_id("justice"), artist_id("air")];
    let others = [artist_id("air"), artist_id("cassius")];

    assert!(!kept.is_stale(&same, day(17)));
    assert!(kept.is_stale(&same, day(18)));
    assert!(kept.is_stale(&others, day(10)));
}

#[test]
fn reuses_a_mix_for_a_day() {
    let mix = KeptMix {
        seed_cover: None,
        subject: MixSubject::Artist("Air".to_owned()),
        made_at: day(10),
        tracks: Vec::new(),
    };

    assert!(mix.is_fresh(day(11)));
    assert!(!mix.is_fresh(day(12)));
}

fn genre(title: &str, artists: &[&str]) -> GenrePlaylist {
    GenrePlaylist {
        id: title.to_owned(),
        title: title.to_owned(),
        artists: artists.iter().map(|&artist| artist.to_owned()).collect(),
    }
}

/// Each artist named is heard once, those given a weight as often as said.
fn weighed(found: Vec<GenrePlaylist>, heavier: &[(&str, usize)]) -> Vec<String> {
    let names = found.iter().flat_map(|playlist| playlist.artists.clone());
    let habits: Vec<ArtistHabit> = names
        .map(|name| {
            let told = heavier.iter().find(|(heavy, _)| *heavy == name);
            ArtistHabit {
                weight: told.map_or(1, |(_, weight)| *weight),
                artist_id: None,
                favourite: track(&name),
                name,
            }
        })
        .collect();
    let picked = pick_genres(found, &habits).into_iter();
    picked.map(|playlist| playlist.title).collect()
}

fn picked(found: Vec<GenrePlaylist>) -> Vec<String> {
    weighed(found, &[])
}

#[test]
fn offers_the_genres_with_most_artists_then_those_with_others() {
    let found = vec![
        genre("hard rock", &["queen", "kiss", "sum 41"]),
        genre("party", &["queen", "toto", "kiss"]),
        genre("classics", &["queen", "toto", "kiss", "bowie"]),
    ];

    assert_eq!(vec!["classics", "hard rock"], picked(found));
}

#[test]
fn offers_first_the_genre_of_the_artists_heard_the_most() {
    let found = vec![
        genre("classics", &["queen", "toto", "kiss", "bowie"]),
        genre("punk", &["sum 41", "blink-182", "green day"]),
    ];

    assert_eq!(vec!["punk", "classics"], weighed(found, &[("sum 41", 30)]));
}

#[test]
fn offers_no_genre_with_too_few_of_the_artists() {
    assert!(picked(vec![genre("jazz", &["queen", "toto"])]).is_empty());
}

#[test]
fn offers_a_genre_title_once() {
    let found = vec![
        genre("new rock", &["queen", "kiss", "toto"]),
        genre("new rock", &["muse", "sum 41", "blur"]),
    ];

    assert_eq!(vec!["new rock"], picked(found));
}

#[test]
fn asks_for_the_genres_again_after_a_week_or_for_other_artists() {
    let artists = vec!["Air".to_owned()];
    let kept = GenreSuggestions {
        artists: artists.clone(),
        made_at: day(1),
        genres: Vec::new(),
    };

    assert!(!kept.is_stale(&artists, day(8)));
    assert!(kept.is_stale(&artists, day(9)));
    assert!(kept.is_stale(&["Justice".to_owned()], day(1)));
}

#[test]
fn reads_back_what_a_mix_is_around_from_its_key() {
    let genre = MixSubject::Genre("Hard Rock".to_owned());
    let artist = MixSubject::Artist("Air".to_owned());

    assert_eq!(genre, MixSubject::from_key(&genre.key()));
    assert_eq!(artist, MixSubject::from_key(&artist.key()));
}
