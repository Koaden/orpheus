use anyhow::Result;
use orpheus_application::{Listening, PlaybackError};
use orpheus_infrastructure::{MpvPlayer, SystemRandom, YtDlp};

use crate::command::{Command, HELP};
use crate::display::{describe, print_tracks};

type Session = Listening<YtDlp, YtDlp, MpvPlayer, SystemRandom>;

/// Turns commands into use case calls and shows their outcome.
pub struct Controller {
    listening: Session,
}

impl Controller {
    pub fn new(listening: Session) -> Self {
        Self { listening }
    }

    /// Track numbers refer to the last search.
    pub fn execute(&mut self, command: Command) -> Result<()> {
        match command {
            Command::Search(query) => {
                self.listening.search(&query)?;
                print_tracks(self.listening.results().iter(), None);
            }
            Command::Play(index) => {
                self.listening.play(index)?;
                self.announce();
            }
            Command::From(index) => {
                self.listening.play_from(index)?;
                self.announce();
            }
            Command::Add(index) => {
                if self.listening.add(index)? {
                    self.announce();
                }
            }
            Command::Next => {
                if self.listening.play_next()? {
                    self.announce();
                } else {
                    println!("end of the queue");
                }
            }
            Command::Previous => {
                self.listening.previous()?;
                self.announce();
            }
            Command::Pause => self.listening.toggle_pause()?,
            Command::Stop => self.listening.stop(),
            Command::Queue => {
                let queue = self.listening.queue();
                print_tracks(queue.tracks(), Some(queue.position()));
            }
            Command::Shuffle(shuffled) => self.listening.set_shuffle(shuffled),
            Command::Repeat(repeat) => self.listening.set_repeat_one(repeat),
            Command::End(end_of_queue) => self.listening.set_end_of_queue(end_of_queue),
            Command::Help => println!("{HELP}"),
            Command::Quit => {}
        }
        Ok(())
    }

    /// To call regularly. Returns whether another track started.
    pub fn tick(&mut self) -> Result<bool, PlaybackError> {
        let started = self.listening.advance_if_finished()?;
        if started {
            println!();
            self.announce();
        }
        Ok(started)
    }

    fn announce(&self) {
        if let Some(track) = self.listening.queue().current() {
            println!("playing: {}", describe(track));
        }
    }
}
