use orpheus_cli::command::{Command, parse};

#[test]
fn reads_track_numbers_from_one() {
    assert_eq!(Some(Command::Play(0)), parse("play 1"));
    assert_eq!(None, parse("play 0"));
}

#[test]
fn keeps_every_word_of_a_search() {
    let expected = Command::Search("around the world".into());

    assert_eq!(Some(expected), parse(" search around the world "));
}
