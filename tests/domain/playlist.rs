use orpheus_domain::{
    AlbumId, ArtistId, MixLink, MixSubject, PlaylistArt, PlaylistError, PlaylistId,
    PlaylistPicture, is_on_device,
};
use orpheus_tests::{playlist_id, track};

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

#[test]
fn takes_no_blank_identifier() {
    assert_eq!(None, PlaylistId::new(" "));
    assert_eq!(None, ArtistId::new(""));
    assert_eq!(None, AlbumId::new(""));
}

#[test]
fn lets_the_liked_songs_be_neither_deleted_renamed_nor_pictured() {
    let liked = PlaylistId::liked();

    assert_eq!(Err(PlaylistError::LikedSongsStay), liked.ensure_deletable());
    assert_eq!(
        Err(PlaylistError::LikedSongsKeepTheirName),
        liked.ensure_renamable()
    );
    assert_eq!(
        Err(PlaylistError::LikedSongsKeepTheirHeart),
        liked.ensure_picturable()
    );
}

#[test]
fn lets_any_other_playlist_be_deleted_renamed_and_pictured() {
    let evening = playlist_id("evening");

    assert_eq!(Ok(()), evening.ensure_deletable());
    assert_eq!(Ok(()), evening.ensure_renamable());
    assert_eq!(Ok(()), evening.ensure_picturable());
}

#[test]
fn counts_a_list_as_on_the_device_once_all_of_it_is() {
    let tracks = [track("a"), track("b")];

    assert!(is_on_device(&tracks, |_| true));
    assert!(!is_on_device(&tracks, |id| id == track("a").id()));
    assert!(!is_on_device(&[], |_| true));
}

#[test]
fn a_kept_mix_keeps_the_cover_of_the_mix() {
    let mix = MixLink {
        subject: MixSubject::Artist("Air".into()),
        cover: Some("seed".to_owned()),
    };

    let art = PlaylistArt::of_playlist(None, Some(&mix), covers(&["a", "b", "c", "d"]));

    assert_eq!(PlaylistArt::Cover("seed".to_owned()), art);
}
