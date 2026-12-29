use orpheus_domain::{PlaylistArt, PlaylistError, PlaylistPicture};

fn covers(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

#[test]
fn makes_a_mosaic_of_the_first_four_different_covers() {
    let art = PlaylistArt::of(None, covers(&["a", "a", "b", "c", "b", "d", "e"]));

    let mosaic = ["a", "b", "c", "d"].map(str::to_owned);
    assert_eq!(PlaylistArt::Mosaic(mosaic), art);
}

#[test]
fn shows_the_first_cover_until_four_are_different() {
    let art = PlaylistArt::of(None, covers(&["a", "b", "c", "a"]));

    assert_eq!(PlaylistArt::Cover("a".to_owned()), art);
}

#[test]
fn has_nothing_to_show_without_a_cover() {
    assert_eq!(PlaylistArt::Blank, PlaylistArt::of(None, Vec::new()));
}

#[test]
fn prefers_the_chosen_picture_to_the_covers() -> Result<(), PlaylistError> {
    let picture = PlaylistPicture::new("data:image/jpeg;base64,AAAA")?;

    let art = PlaylistArt::of(Some(picture.clone()), covers(&["a", "b", "c", "d"]));

    assert_eq!(PlaylistArt::Picture(picture), art);
    Ok(())
}

#[test]
fn refuses_a_picture_that_is_not_an_image_or_is_too_large() {
    let elsewhere = PlaylistPicture::new("https://example.com/cover.jpg");
    let huge = PlaylistPicture::new(format!("data:image/jpeg;base64,{}", "A".repeat(1_000_000)));

    assert_eq!(Err(PlaylistError::PictureRefused), elsewhere);
    assert_eq!(Err(PlaylistError::PictureRefused), huge);
}
