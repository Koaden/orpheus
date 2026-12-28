use anyhow::Result;
use orpheus_application::{PlayQueueError, Session as ApplicationSession};
use orpheus_infrastructure::{MpvAudioPlayer, SystemRandomness, YtDlp};

use crate::command::{Command, HELP};
use crate::display::{describe, print_tracks};

type Session = ApplicationSession<YtDlp, YtDlp, MpvAudioPlayer, SystemRandomness>;

/// Turns commands into use case calls and shows their outcome.
pub struct Controller {
    session: Session,
}

impl Controller {
    pub fn new(session: Session) -> Self {
        Self { session }
    }

    /// Track numbers refer to the last search.
    pub fn execute(&mut self, command: Command) -> Result<()> {
        match command {
            Command::Search(query) => {
                self.session.search(&query)?;
                print_tracks(self.session.results().iter(), None);
            }
            Command::Play(index) => {
                self.session.play(index)?;
                self.announce();
            }
            Command::From(index) => {
                self.session.play_from(index)?;
                self.announce();
            }
            Command::Add(index) => {
                if self.session.add(index)? {
                    self.announce();
                }
            }
            Command::Next => {
                if self.session.play_next()? {
                    self.announce();
                } else {
                    println!("end of the queue");
                }
            }
            Command::Previous => {
                self.session.previous()?;
                self.announce();
            }
            Command::Pause => self.session.play_track.toggle_pause()?,
            Command::Stop => self.session.play_track.stop(),
            Command::Queue => {
                let queue = self.session.queue();
                print_tracks(queue.tracks(), Some(queue.position()));
            }
            Command::Shuffle(shuffled) => self.session.set_shuffle(shuffled),
            Command::Repeat(repeat) => self.session.set_repeat_one(repeat),
            Command::End(end_of_queue) => self.session.set_end_of_queue(end_of_queue),
            Command::Help => println!("{HELP}"),
            Command::Quit => {}
        }
        Ok(())
    }

    /// To call regularly. Returns whether another track started.
    pub fn tick(&mut self) -> Result<bool, PlayQueueError> {
        let started = self.session.advance_if_finished()?;
        if started {
            println!();
            self.announce();
        }
        Ok(started)
    }

    fn announce(&self) {
        if let Some(track) = self.session.queue().current() {
            println!("playing: {}", describe(track));
        }
    }
}
