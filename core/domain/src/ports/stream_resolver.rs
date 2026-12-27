use crate::{ResolveError, StreamUrl, Track};

/// Which stream to ask for, when a track has several.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamNeed {
    /// The best quality, at the risk of being refused when played.
    Fast,
    /// Lower quality, for a track whose fast stream could not be played.
    Reliable,
}

pub trait StreamResolver {
    fn resolve(&self, track: &Track, need: StreamNeed) -> Result<StreamUrl, ResolveError>;
}
