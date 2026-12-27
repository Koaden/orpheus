//! Adapters implementing the domain ports.

mod mpv;
mod random;
mod ytdlp;

pub use mpv::MpvPlayer;
pub use random::SystemRandom;
pub use ytdlp::{Workers, YtDlp, YtDlpBridge, parse_tracks, read_answer};
