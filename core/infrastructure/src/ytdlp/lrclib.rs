use std::time::Duration;

use orpheus_domain::{
    LyricsCandidate, LyricsError, LyricsSource, PlainLyrics, SongName, SyncedLyrics, Track, Version,
};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Workers, YtDlpBridge};

/// LRCLIB asks who is calling.
const AGENT: &str = concat!("Orpheus/", env!("CARGO_PKG_VERSION"));

/// The lyrics of lrclib.net, asked by the same worker as yt-dlp.
#[derive(Clone)]
pub struct LrclibLyricsSource<B = Workers> {
    bridge: B,
}

impl<B: YtDlpBridge> LrclibLyricsSource<B> {
    pub fn new(bridge: B) -> Self {
        Self { bridge }
    }
}

impl<B: YtDlpBridge> LyricsSource for LrclibLyricsSource<B> {
    fn candidates(&self, track: &Track) -> Result<Vec<LyricsCandidate>, LyricsError> {
        let songs: Vec<Value> = SongName::of(track)
            .into_iter()
            .map(|name| json!({"title": name.title, "artist": name.artist}))
            .collect();
        let request = json!({
            "op": "lyrics",
            "songs": songs,
            "seconds": track.duration.map(|duration| duration.as_secs()),
            "agent": AGENT,
        });
        parse(self.bridge.ask(&request).map_err(LyricsError)?)
    }
}

#[derive(Deserialize)]
struct Matches {
    matches: Vec<Match>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Match {
    #[serde(default)]
    track_name: String,
    #[serde(default)]
    album_name: Option<String>,
    duration: Option<f64>,
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
    #[serde(default)]
    instrumental: bool,
}

fn parse(answer: Value) -> Result<Vec<LyricsCandidate>, LyricsError> {
    let answer: Matches = serde_json::from_value(answer)
        .map_err(|error| LyricsError(format!("unexpected LRCLIB answer: {error}")))?;
    let candidates = answer.matches.into_iter().map(|found| LyricsCandidate {
        version: Version::on_album(
            &found.track_name,
            found.album_name.as_deref().unwrap_or_default(),
        ),
        duration: found
            .duration
            .and_then(|seconds| Duration::try_from_secs_f64(seconds).ok()),
        synced: found.synced_lyrics.as_deref().and_then(SyncedLyrics::parse),
        plain: found.plain_lyrics.as_deref().and_then(PlainLyrics::new),
        instrumental: found.instrumental,
        same_recording: false,
    });
    Ok(candidates.collect())
}
