use orpheus_application::FallbackLyrics;
use orpheus_domain::{LyricsError, LyricsSource};
use orpheus_tests::track;

use crate::fakes::FixedLyrics;

fn down() -> FixedLyrics {
    FixedLyrics {
        down: true,
        ..FixedLyrics::default()
    }
}

#[test]
fn leaves_the_second_source_alone_when_the_first_has_lyrics() -> Result<(), LyricsError> {
    let second = FixedLyrics::singing("other");
    let source = FallbackLyrics::new(FixedLyrics::singing("la la"), second.clone());

    source.candidates(&track("a"))?;

    assert_eq!(0, *second.asked.borrow());
    Ok(())
}

#[test]
fn asks_the_second_source_when_the_first_has_nothing_or_fails() -> Result<(), LyricsError> {
    for first in [FixedLyrics::default(), down()] {
        let source = FallbackLyrics::new(first, FixedLyrics::singing("la la"));

        assert_eq!(1, source.candidates(&track("a"))?.len());
    }
    Ok(())
}

#[test]
fn says_the_first_source_failed_when_the_second_cannot_make_up_for_it() {
    let source = FallbackLyrics::new(down(), FixedLyrics::default());

    assert!(source.candidates(&track("a")).is_err());
}
