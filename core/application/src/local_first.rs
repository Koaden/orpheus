use orpheus_domain::{DownloadLibrary, ResolveError, StreamNeed, StreamResolver, StreamUrl, Track};

/// Decorates a resolver so that a downloaded track is always played from its file.
pub struct LocalFirst<R, L> {
    remote: R,
    downloads: L,
}

impl<R, L> LocalFirst<R, L> {
    pub fn new(remote: R, downloads: L) -> Self {
        Self { remote, downloads }
    }
}

impl<R: StreamResolver, L: DownloadLibrary> StreamResolver for LocalFirst<R, L> {
    fn resolve(&self, track: &Track, need: StreamNeed) -> Result<StreamUrl, ResolveError> {
        // A library that cannot be read is no reason not to stream.
        match self.downloads.downloaded_file(track.id()) {
            Ok(Some(file)) => Ok(StreamUrl(file.to_string_lossy().into_owned())),
            _ => self.remote.resolve(track, need),
        }
    }
}
