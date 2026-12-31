//! What the session keeps of the listening: the history, the place left and the volume.

use std::time::Duration;

use orpheus_domain::{
    Album, HistoryError, LibraryError, PlayLog, Played, QueueSnapshot, Track, Volume,
    VolumeControl, VolumeMemory,
};

use super::{Ports, Session, SessionError};
use crate::edit_playlists::ListedPlaylist;

const RECENT_COLLECTIONS: usize = 8;

/// A playlist or album played lately, as it is now.
pub enum RecentCollection {
    Playlist(ListedPlaylist),
    Album(Album),
}

impl<P: Ports> Session<P> {
    /// To call once at launch: what was last heard waits, paused, where it was left,
    /// in the queue it was part of.
    pub fn restore_resume_point(&mut self) -> Result<(), SessionError> {
        let point = self.resume_point.remembered()?;
        let kept = self.resume_point.remembered_queue()?;
        let Some(queue) = kept.or_else(|| {
            let last = point.as_ref()?.track().clone();
            Some(QueueSnapshot::of(last))
        }) else {
            return Ok(());
        };
        // The place left is only good for the track it was left in.
        let from = point
            .filter(|point| {
                queue
                    .current()
                    .is_some_and(|current| current.id() == point.track().id())
            })
            .map_or(Duration::ZERO, |point| point.position());
        self.play_queue.cue(queue, from)?;
        Ok(())
    }

    /// To call regularly, so that the next launch starts where this one stops.
    pub fn keep_resume_point(&mut self) -> Result<(), LibraryError> {
        self.resume_point.observe_queue(self.play_queue.queue())?;
        let position = self.play_queue.track_mut().position();
        self.resume_point
            .observe(self.play_queue.track().current(), position)
    }

    /// To call regularly, so that what is heard gets into the history. Returns whether
    /// the recent tracks changed.
    pub fn log_listen(&mut self) -> Result<bool, HistoryError> {
        let position = self.play_queue.track_mut().position();
        self.log_listens
            .observe(self.play_queue.track().current_play(), position)
    }

    /// Stops for good, recording what was being heard.
    pub fn close(&mut self) -> Result<(), HistoryError> {
        let logged = self.log_listen();
        // Losing the place to resume from is no reason to lose the history too.
        if let Err(error) = self.keep_resume_point() {
            log::warn!("resume point not kept: {error}");
        }
        self.play_queue.track_mut().stop();
        logged?;
        self.log_listens.finish().map(drop)
    }

    pub fn recent_tracks(&self) -> Result<Vec<Track>, HistoryError> {
        self.log_listens.recent_tracks()
    }

    /// Every playlist and album ever played, most recent first.
    pub fn played(&self) -> Result<Vec<Played>, LibraryError> {
        self.library.played()
    }

    /// The playlists and albums played last, most recent first. Deleted playlists
    /// and singles are left out.
    pub fn recent_collections(&self) -> Result<Vec<RecentCollection>, LibraryError> {
        let mut playlists = self.listed_playlists(None)?;
        let played = self.played()?.into_iter();
        Ok(played
            .filter_map(|played| match played {
                Played::Playlist(id) => {
                    let index = playlists.iter().position(|one| one.playlist.id == id)?;
                    Some(RecentCollection::Playlist(playlists.swap_remove(index)))
                }
                Played::Album(album) => {
                    (!album.is_single()).then_some(RecentCollection::Album(album))
                }
            })
            .take(RECENT_COLLECTIONS)
            .collect())
    }
}

/// Where the player has a volume of its own.
impl<P: Ports> Session<P>
where
    P::Player: VolumeControl,
    P::Library: VolumeMemory,
{
    /// To call once at launch.
    pub fn restore_volume(&mut self) -> Result<(), SessionError> {
        if let Some(volume) = self.library.remembered_volume()? {
            self.play_queue.track_mut().set_volume(volume)?;
        }
        Ok(())
    }

    pub fn set_volume(&mut self, volume: Volume) -> Result<(), SessionError> {
        self.play_queue.track_mut().set_volume(volume)?;
        Ok(self.library.remember_volume(volume)?)
    }
}
