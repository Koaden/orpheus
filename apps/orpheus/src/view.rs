use orpheus_domain::{EndOfQueue, Track};
use serde::Serialize;

use crate::platform::{self, Session};

/// What the page shows.
#[derive(Clone, PartialEq, Serialize)]
pub struct View {
    results: Vec<TrackView>,
    queue: Vec<TrackView>,
    /// Position of the current track in the queue.
    position: usize,
    now: Option<TrackView>,
    /// The track the next button leads to, unknown until the radio has answered.
    following: Option<TrackView>,
    can_skip: bool,
    shuffle: bool,
    repeat_one: bool,
    end: &'static str,
    /// None where the device sets the volume.
    volume: Option<u8>,
}

#[derive(Clone, PartialEq, Serialize)]
struct TrackView {
    id: String,
    title: String,
    artist: String,
    seconds: Option<u64>,
}

impl From<&Session> for View {
    fn from(session: &Session) -> Self {
        Self {
            results: session.results().iter().map(TrackView::from).collect(),
            queue: session.queue().tracks().map(TrackView::from).collect(),
            position: session.queue().position(),
            now: session.play_track.current().map(TrackView::from),
            following: session.queue().following().map(TrackView::from),
            can_skip: session.queue().can_skip(),
            shuffle: session.queue().is_shuffled(),
            repeat_one: session.queue().is_repeating_one(),
            end: match session.queue().end_of_queue() {
                EndOfQueue::Radio => "radio",
                EndOfQueue::Stop => "stop",
                EndOfQueue::Repeat => "repeat",
            },
            volume: platform::volume(session),
        }
    }
}

impl From<&Track> for TrackView {
    fn from(track: &Track) -> Self {
        Self {
            id: track.id.to_string(),
            title: track.title.clone(),
            artist: track.artist.clone(),
            seconds: track.duration.map(|duration| duration.as_secs()),
        }
    }
}
