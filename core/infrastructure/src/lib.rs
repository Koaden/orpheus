//! Adapters implementing the domain ports.

mod mpv;
mod random;
mod sqlite;
mod ytdlp;

pub use mpv::MpvAudioPlayer;
pub use random::SystemRandomness;
pub use sqlite::SqliteLibrary;
pub use ytdlp::{
    DownloadFolder, LrclibLyricsSource, Workers, YouTubeLyricsSource, YtDlp, YtDlpBridge,
    parse_album, parse_artist, parse_search, parse_tracks, read_answer,
};
