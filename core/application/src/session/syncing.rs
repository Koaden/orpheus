//! What a sync changes for a session, beyond what it reads from the library.

use orpheus_domain::{LibraryError, Playback, PlaylistId, ResumePoint, Track};

use super::{Ports, Session, SessionError};

impl<P: Ports> Session<P> {
    /// Whether a track is being heard.
    pub fn playing(&self) -> bool {
        self.play_queue.track().paused() == Some(false)
    }

    /// What is on the player, to tell the other devices. None when nothing is.
    pub fn playback(&mut self) -> Result<Option<Playback>, LibraryError> {
        if self.play_queue.queue().current().is_none() {
            return Ok(None);
        }
        Ok(Some(Playback {
            queue: self.play_queue.queue().snapshot(),
            position: self.play_queue.track_mut().position().unwrap_or_default(),
            playing: self.playing(),
        }))
    }

    /// Pauses for another device to go on, and tells where this one was.
    pub fn hand_over(&mut self) -> Result<Option<Playback>, SessionError> {
        if self.playing() {
            self.play_queue.toggle_pause()?;
            self.keep_resume_point()?;
        }
        Ok(self.playback()?)
    }

    /// Goes on with what another device had, where it was.
    pub fn pick_up(&mut self, playback: &Playback) -> Result<(), SessionError> {
        let queue = &playback.queue;
        let Some(current) = queue.tracks.get(queue.position) else {
            return Ok(());
        };
        let from = ResumePoint::new(current.clone(), playback.position).position();
        self.play_queue.cue(queue.clone(), from)?;
        self.source = None;
        Ok(self.play_queue.toggle_pause()?)
    }

    /// To call before a sync, which [`Self::downloads_due`] is then told about.
    pub fn playlists_on_device(&self) -> Result<Vec<PlaylistId>, LibraryError> {
        Ok(self
            .listed_playlists(None)?
            .into_iter()
            .filter(|listed| listed.downloaded)
            .map(|listed| listed.playlist.id)
            .collect())
    }

    /// The tracks a sync added to playlists that were on the device, to download.
    pub fn downloads_due(&mut self, kept: &[PlaylistId]) -> Result<Vec<Track>, LibraryError> {
        let mut due = Vec::new();
        for playlist in kept {
            let listed = self.playlists.tracks(playlist)?;
            due.extend(self.on_device.download_missing(listed)?);
        }
        Ok(due)
    }
}
