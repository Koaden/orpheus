use orpheus_domain::{CatalogError, PlayerError, ResolveError};

#[test]
fn says_which_part_failed() {
    let cause = || "offline".to_owned();

    assert_eq!(
        "catalog unavailable: offline",
        CatalogError(cause()).to_string()
    );
    assert_eq!(
        "cannot get an audio stream: offline",
        ResolveError(cause()).to_string()
    );
    assert_eq!(
        "audio player failed: offline",
        PlayerError(cause()).to_string()
    );
}
