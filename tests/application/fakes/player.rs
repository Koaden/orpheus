use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use orpheus_domain::{
    AudioPlayer, PlayerError, PlayerStatus, ResolveError, StreamNeed, StreamResolver, StreamUrl,
    Track, Volume, VolumeControl,
};

pub struct UrlFromId;

impl StreamResolver for UrlFromId {
    fn resolve(&self, track: &Track, need: StreamNeed) -> Result<StreamUrl, ResolveError> {
        if track.id().to_string() == "youtube:broken" {
            return Err(ResolveError("private video".into()));
        }
        Ok(match need {
            StreamNeed::Fast => StreamUrl(track.id().to_string()),
            StreamNeed::Reliable => StreamUrl(format!("reliable {}", track.id())),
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
    fn play(&mut self, track: &Track, url: &StreamUrl, from: Duration) -> Result<(), PlayerError> {
        if !from.is_zero() {
            *self.position.borrow_mut() = Some(from);
        }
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
