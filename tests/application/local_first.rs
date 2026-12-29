use std::path::Path;

use orpheus_application::LocalFirst;
use orpheus_domain::{DownloadLibrary, ResolveError, StreamNeed, StreamResolver, StreamUrl};
use orpheus_tests::track;

use crate::fakes::{MemoryDownloads, UrlFromId};

fn resolved(downloads: MemoryDownloads) -> Result<StreamUrl, ResolveError> {
    LocalFirst::new(UrlFromId, downloads).resolve(&track("a"), StreamNeed::Fast)
}

#[test]
fn plays_a_downloaded_track_from_its_file() -> Result<(), Box<dyn std::error::Error>> {
    let mut downloads = MemoryDownloads::default();
    downloads.keep_download(&track("a"), Path::new("a.webm"))?;

    assert_eq!(StreamUrl("a.webm".to_owned()), resolved(downloads)?);
    Ok(())
}

#[test]
fn streams_a_track_that_is_not_downloaded() -> Result<(), ResolveError> {
    let url = resolved(MemoryDownloads::default())?;

    assert_eq!(StreamUrl("youtube:a".to_owned()), url);
    Ok(())
}
