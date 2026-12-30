use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use orpheus_application::{PlayQueueError, Session, SessionError};
use orpheus_domain::{
    AudioPlayer, CatalogError, PlayerError, PlayerStatus, ResolveError, StreamNeed, StreamResolver,
    StreamUrl, Track, TrackCatalog, Volume, VolumeControl,
};
use orpheus_tests::AlwaysFirst;

#[derive(Clone, Default)]
pub struct FixedCatalog {
    pub found: Vec<Track>,
    pub radio: Vec<Track>,
}

impl TrackCatalog for FixedCatalog {
    fn search(&self, _query: &str) -> Result<Vec<Track>, CatalogError> {
        Ok(self.found.clone())
    }

    fn radio(&self, _seed: &Track) -> Result<Vec<Track>, CatalogError> {
        Ok(self.radio.clone())
    }
}

pub type Listener = Session<FixedCatalog, UrlFromId, RecordingPlayer, AlwaysFirst>;

/// A session whose search has found these tracks, with an empty radio.
pub fn searched(found: Vec<Track>, player: &RecordingPlayer) -> Result<Listener, SessionError> {
    with_radio(found, Vec::new(), player)
}

pub fn with_radio(
    found: Vec<Track>,
    radio: Vec<Track>,
    player: &RecordingPlayer,
) -> Result<Listener, SessionError> {
    let catalog = FixedCatalog { found, radio };
    let mut session = Session::new(catalog, UrlFromId, player.clone(), AlwaysFirst);
    session.search("query").map_err(PlayQueueError::from)?;
    Ok(session)
}

pub struct UrlFromId;

impl StreamResolver for UrlFromId {
    fn resolve(&self, track: &Track, need: StreamNeed) -> Result<StreamUrl, ResolveError> {
        if track.id.to_string() == "youtube:broken" {
            return Err(ResolveError("private video".into()));
        }
        Ok(match need {
            StreamNeed::Fast => StreamUrl(track.id.to_string()),
            StreamNeed::Reliable => StreamUrl(format!("reliable {}", track.id)),
        })
    }
}

#[derive(Clone, Default)]
pub struct RecordingPlayer {
    pub played: Rc<RefCell<Vec<String>>>,
    /// The titles the player was given to show.
    pub shown: Rc<RefCell<Vec<String>>>,
    pub finished: Rc<RefCell<bool>>,
    pub failed: Rc<RefCell<bool>>,
    pub idle: Rc<RefCell<bool>>,
    pub paused: Rc<RefCell<bool>>,
    /// Whether the player was stopped for good since it last played.
    pub stopped: Rc<RefCell<bool>>,
    /// Where the player says it is, moved by seeking.
    pub position: Rc<RefCell<Option<Duration>>>,
    pub volume: Rc<RefCell<Volume>>,
}

impl AudioPlayer for RecordingPlayer {
    fn play(&mut self, track: &Track, url: &StreamUrl) -> Result<(), PlayerError> {
        self.shown.borrow_mut().push(track.title.clone());
        self.played.borrow_mut().push(url.0.clone());
        *self.finished.borrow_mut() = false;
        *self.failed.borrow_mut() = false;
        *self.idle.borrow_mut() = false;
        *self.stopped.borrow_mut() = false;
        *self.paused.borrow_mut() = false;
        Ok(())
    }

    fn toggle_pause(&mut self) -> Result<(), PlayerError> {
        let paused = *self.paused.borrow();
        *self.paused.borrow_mut() = !paused;
        Ok(())
    }

    fn paused(&self) -> Option<bool> {
        Some(*self.paused.borrow())
    }

    fn stop(&mut self) {
        *self.stopped.borrow_mut() = true;
        self.interrupt();
    }

    fn interrupt(&mut self) {
        *self.finished.borrow_mut() = false;
    }

    fn status(&mut self) -> PlayerStatus {
        if *self.idle.borrow() {
            PlayerStatus::Idle
        } else if *self.failed.borrow() {
            PlayerStatus::Failed
        } else if *self.finished.borrow() {
            PlayerStatus::Finished
        } else {
            PlayerStatus::Playing
        }
    }

    fn position(&mut self) -> Option<Duration> {
        *self.position.borrow()
    }

    fn seek(&mut self, position: Duration) -> Result<(), PlayerError> {
        *self.position.borrow_mut() = Some(position);
        Ok(())
    }
}

impl VolumeControl for RecordingPlayer {
    fn volume(&self) -> Volume {
        *self.volume.borrow()
    }

    fn set_volume(&mut self, volume: Volume) -> Result<(), PlayerError> {
        *self.volume.borrow_mut() = volume;
        Ok(())
    }
}
