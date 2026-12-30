use std::time::Duration;

use orpheus_domain::{
    LyricLine, LyricsCandidate, LyricsError, LyricsSource, PlainLyrics, Source, SyncedLyrics,
    Track, Version,
};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Workers, YtDlpBridge};

/// The lyrics `YouTube` Music shows for the very video being played.
#[derive(Clone)]
pub struct YouTubeLyricsSource<B = Workers> {
    bridge: B,
}

impl<B: YtDlpBridge> YouTubeLyricsSource<B> {
    pub fn new(bridge: B) -> Self {
        Self { bridge }
    }
}

impl<B: YtDlpBridge> LyricsSource for YouTubeLyricsSource<B> {
    fn candidates(&self, track: &Track) -> Result<Vec<LyricsCandidate>, LyricsError> {
        let Source::YouTube { video_id } = track.source();
        let request = json!({"op": "video_lyrics", "video_id": video_id});
        let answer = self.bridge.ask(&request).map_err(LyricsError)?;
        parse(track, answer)
    }
}

#[derive(Deserialize)]
struct Shown {
    synced: Option<Vec<(u64, String)>>,
    plain: Option<String>,
}

fn parse(track: &Track, answer: Value) -> Result<Vec<LyricsCandidate>, LyricsError> {
    let shown: Shown = serde_json::from_value(answer)
        .map_err(|error| LyricsError(format!("unexpected YouTube Music answer: {error}")))?;
    let synced = shown.synced.and_then(|lines| {
        let lines = lines.into_iter().map(|(at, text)| LyricLine {
            at: Duration::from_millis(at),
            text,
        });
        SyncedLyrics::new(lines.collect())
    });
    let plain = shown.plain.as_deref().and_then(PlainLyrics::new);
    if synced.is_none() && plain.is_none() {
        return Ok(Vec::new());
    }
    // Attached to the video itself: the same version and the same length.
    Ok(vec![LyricsCandidate {
        version: Version::of(&track.title),
        duration: track.duration,
        synced,
        plain,
        instrumental: false,
        same_recording: true,
    }])
}
