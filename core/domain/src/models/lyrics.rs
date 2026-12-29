use std::time::Duration;

use super::{Track, Version};

/// How far a length may be from the track's for its timing to be trusted.
const DURATION_TOLERANCE: Duration = Duration::from_secs(2);

/// What is sung in a track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lyrics {
    Synced(SyncedLyrics),
    Plain(PlainLyrics),
    Instrumental,
}

/// Lyrics without timing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlainLyrics(String);

impl PlainLyrics {
    /// None for a blank text.
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        (!text.is_empty()).then(|| Self(text.to_owned()))
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

/// One line and when it is sung. Its text is empty during a break.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricLine {
    pub at: Duration,
    pub text: String,
}

/// Lines in the order they are sung, at least one of them with words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncedLyrics(Vec<LyricLine>);

impl SyncedLyrics {
    pub fn new(mut lines: Vec<LyricLine>) -> Option<Self> {
        lines.sort_by_key(|line| line.at);
        let worded = lines.iter().any(|line| !line.text.is_empty());
        worded.then_some(Self(lines))
    }

    /// Reads the LRC format: `[mm:ss.xx] words`, a line possibly sung several times.
    /// Anything else, such as the tags naming the song, is left out.
    pub fn parse(lrc: &str) -> Option<Self> {
        Self::new(lrc.lines().flat_map(timed_lines).collect())
    }

    pub fn lines(&self) -> &[LyricLine] {
        &self.0
    }

    /// The line being sung at a position, None before the first one.
    pub fn line_at(&self, position: Duration) -> Option<usize> {
        let sung = self.0.partition_point(|line| line.at <= position);
        sung.checked_sub(1)
    }
}

fn timed_lines(mut rest: &str) -> Vec<LyricLine> {
    let mut times = Vec::new();
    while let Some((tag, after)) = rest.trim_start().strip_prefix('[').and_then(cut_tag) {
        let Some(at) = timestamp(tag) else { break };
        times.push(at);
        rest = after;
    }
    let text = rest.trim();
    times
        .into_iter()
        .map(|at| LyricLine {
            at,
            text: text.to_owned(),
        })
        .collect()
}

fn cut_tag(opened: &str) -> Option<(&str, &str)> {
    opened.split_once(']')
}

fn timestamp(tag: &str) -> Option<Duration> {
    let (minutes, seconds) = tag.split_once(':')?;
    let minutes: u64 = minutes.parse().ok()?;
    let seconds: f64 = seconds.parse().ok()?;
    let seconds = Duration::try_from_secs_f64(seconds).ok()?;
    let minutes = Duration::from_secs(minutes.checked_mul(60)?);
    minutes.checked_add(seconds)
}

/// What a source holds for a song that may be the track asked about.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LyricsCandidate {
    pub version: Version,
    pub duration: Option<Duration>,
    pub synced: Option<SyncedLyrics>,
    pub plain: Option<PlainLyrics>,
    pub instrumental: bool,
    /// Attached to the recording itself, whose length then needs no comparing.
    pub same_recording: bool,
}

impl Lyrics {
    /// The best lyrics for a track. Timing is only trusted from the same version of the song,
    /// as long as the track; words alone can come from any other one, the closest first.
    pub fn choose(track: &Track, mut candidates: Vec<LyricsCandidate>) -> Option<Self> {
        let (length, version) = (track.duration, Version::of(&track.title));
        let gap = |candidate: &LyricsCandidate| match (length, candidate.duration) {
            _ if candidate.same_recording => Duration::ZERO,
            (Some(length), Some(duration)) => length.abs_diff(duration),
            _ => Duration::MAX,
        };
        candidates.sort_by_key(gap);
        let fitting = || {
            candidates
                .iter()
                .take_while(|candidate| gap(candidate) <= DURATION_TOLERANCE)
        };
        let synced = fitting()
            .filter(|candidate| candidate.version == version)
            .find_map(|candidate| candidate.synced.clone());
        if let Some(synced) = synced {
            return Some(Self::Synced(synced));
        }
        if fitting().any(|candidate| candidate.instrumental) {
            return Some(Self::Instrumental);
        }
        let words = candidates.into_iter().find_map(|candidate| candidate.plain);
        words.map(Self::Plain)
    }
}
