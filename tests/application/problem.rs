use orpheus_application::{PlayTrackError, Problem, SessionError};
use orpheus_domain::{CatalogError, PlaylistError};

/// The words the page has for each code.
const TEXTS: &str = include_str!("../../apps/orpheus/ui/js/texts.js");

#[test]
fn has_words_in_the_page_for_every_problem() {
    for problem in Problem::ALL {
        let key = format!("\"error.{}\"", problem.code());

        assert!(TEXTS.contains(&key), "texts.js lacks {key}");
    }
}

#[test]
fn tells_a_listener_what_they_can_act_on() {
    let offline = SessionError::PlayTrack(PlayTrackError::Offline);

    assert_eq!(Problem::Offline, Problem::from(&offline));
    assert_eq!(
        Problem::NoArtistPage,
        Problem::from(&CatalogError::NoArtistPage)
    );
    assert_eq!(Problem::BlankName, Problem::from(&PlaylistError::BlankName));
    assert_eq!(Problem::Gone, Problem::from(&SessionError::UnknownTrack));
}
