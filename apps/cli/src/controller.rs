use anyhow::{Context, Result};
use orpheus_application::{Playback, PlaybackError, SearchTracks};
use orpheus_domain::Track;
use orpheus_infrastructure::{MpvPlayer, SystemRandom, YtDlp};

use crate::command::{Command, HELP};
use crate::display::{describe, print_tracks};

type Session = Playback<YtDlp, YtDlp, MpvPlayer, SystemRandom>;

/// Turns commands into use case calls and shows their outcome.
pub struct Controller {
    search: SearchTracks<YtDlp>,
    playback: Session,
    /// The last search, which commands refer to by number.
    results: Vec<Track>,
}

impl Controller {
    pub fn new(search: SearchTracks<YtDlp>, playback: Session) -> Self {
        Self {
            search,
            playback,
            results: Vec::new(),
        }
    }

    pub fn execute(&mut self, command: Command) -> Result<()> {
        match command {
            Command::Search(query) => {
                self.results = self.search.run(&query)?;
                print_tracks(self.results.iter(), None);
                self.playback.preload(&self.results);
            }
            Command::Play(index) => {
                let track = self.result(index)?;
                self.playback.play(vec![track], 0)?;
                self.announce();
            }
            Command::From(index) => {
                self.playback.play(self.results.clone(), index)?;
                self.announce();
            }
            Command::Add(index) => {
                let track = self.result(index)?;
                if self.playback.add(track)? {
                    self.announce();
                }
            }
            Command::Next => {
                if self.playback.play_next()? {
                    self.announce();
                } else {
                    println!("end of the queue");
                }
            }
            Command::Previous => {
                self.playback.play_previous()?;
                self.announce();
            }
            Command::Pause => self.playback.toggle_pause()?,
            Command::Stop => self.playback.stop(),
            Command::Queue => {
                let queue = self.playback.queue();
                print_tracks(queue.tracks(), Some(queue.position()));
            }
            Command::Shuffle(shuffled) => self.playback.set_shuffle(shuffled),
            Command::Repeat(repeat) => self.playback.set_repeat_one(repeat),
            Command::End(end_of_queue) => self.playback.set_end_of_queue(end_of_queue),
            Command::Help => println!("{HELP}"),
            Command::Quit => {}
        }
        Ok(())
    }

    /// To call regularly. Returns whether another track started.
    pub fn tick(&mut self) -> Result<bool, PlaybackError> {
        let started = self.playback.advance_if_finished()?;
        if started {
            println!();
            self.announce();
        }
        Ok(started)
    }

    fn result(&self, index: usize) -> Result<Track> {
        self.results.get(index).cloned().context("no such result")
    }

    /// Shows what plays, then prepares what follows while it is playing.
    fn announce(&mut self) {
        if let Some(track) = self.playback.queue().current() {
            println!("playing: {}", describe(track));
        }
        self.playback.prepare_next();
    }
}
