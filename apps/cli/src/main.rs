use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use anyhow::{Context, Result};
use orpheus_application::{Playback, SearchTracks};
use orpheus_cli::command::{self, Command, HELP};
use orpheus_cli::console;
use orpheus_cli::controller::Controller;
use orpheus_infrastructure::{MpvPlayer, SystemRandom, YtDlp};

const TICK: Duration = Duration::from_millis(100);

/// Wires the adapters to the use cases, then runs the read and play loop.
fn main() -> Result<()> {
    let youtube = YtDlp::start().context("cannot start python")?;
    let search = SearchTracks::new(youtube.clone());
    let player = MpvPlayer::default();
    let playback = Playback::new(youtube.clone(), youtube, player, SystemRandom);
    let mut controller = Controller::new(search, playback);
    let lines = console::read_lines();

    println!("{HELP}");
    console::prompt()?;
    loop {
        match lines.recv_timeout(TICK) {
            Ok(line) => {
                match command::parse(&line) {
                    Some(Command::Quit) => return Ok(()),
                    Some(command) => {
                        if let Err(error) = controller.execute(command) {
                            println!("error: {error}");
                        }
                    }
                    None => println!("unknown command, type help"),
                }
                console::prompt()?;
            }
            Err(RecvTimeoutError::Timeout) => match controller.tick() {
                Ok(false) => {}
                Ok(true) => console::prompt()?,
                Err(error) => {
                    println!("\nerror: {error}");
                    console::prompt()?;
                }
            },
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}
