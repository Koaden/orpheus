use std::fs::OpenOptions;
use std::io::{self, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use orpheus_domain::{AudioPlayer, PlayerError, PlayerStatus, StreamUrl, Track};

/// Windows error: the pipe is still serving the previous command.
const PIPE_BUSY: i32 = 231;
const PIPE_ATTEMPTS: u32 = 300;
const PIPE_RETRY_DELAY: Duration = Duration::from_millis(10);

/// One mpv process per track, controlled through its named pipe (Windows).
pub struct MpvPlayer {
    program: String,
    leading_args: Vec<String>,
    process: Option<Child>,
    pipe: String,
}

impl Default for MpvPlayer {
    fn default() -> Self {
        Self::with_command("mpv", Vec::new())
    }
}

impl MpvPlayer {
    /// Runs another program in place of mpv, given `leading_args` before mpv's own.
    pub fn with_command(program: impl Into<String>, leading_args: Vec<String>) -> Self {
        static PLAYERS: AtomicUsize = AtomicUsize::new(0);
        let player = PLAYERS.fetch_add(1, Ordering::Relaxed);
        Self {
            program: program.into(),
            leading_args,
            process: None,
            pipe: format!(r"\\.\pipe\orpheus-mpv-{}-{player}", std::process::id()),
        }
    }

    fn send(&self, message: &[u8]) -> io::Result<()> {
        let mut attempt = 1;
        loop {
            match OpenOptions::new().write(true).open(&self.pipe) {
                Ok(mut pipe) => return pipe.write_all(message),
                Err(error) if is_not_ready(&error) && attempt < PIPE_ATTEMPTS => {
                    attempt += 1;
                    thread::sleep(PIPE_RETRY_DELAY);
                }
                Err(error) => return Err(error),
            }
        }
    }
}

/// The pipe does not exist yet while mpv starts, and is busy right after a command.
fn is_not_ready(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(PIPE_BUSY)
}

impl AudioPlayer for MpvPlayer {
    fn play(&mut self, _track: &Track, url: &StreamUrl) -> Result<(), PlayerError> {
        self.stop();
        let process = Command::new(&self.program)
            .args(&self.leading_args)
            .args(["--no-video", "--no-terminal", "--ytdl=no"])
            .arg(format!("--input-ipc-server={}", self.pipe))
            .arg("--")
            .arg(&url.0)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| PlayerError(format!("cannot start mpv: {error}")))?;
        self.process = Some(process);
        Ok(())
    }

    fn toggle_pause(&mut self) -> Result<(), PlayerError> {
        if self.status() != PlayerStatus::Playing {
            return Err(PlayerError("nothing is playing".into()));
        }
        self.send(b"{\"command\":[\"cycle\",\"pause\"]}\n")
            .map_err(|error| PlayerError(format!("cannot reach mpv: {error}")))
    }

    fn stop(&mut self) {
        if let Some(mut process) = self.process.take() {
            // Both fail only when mpv has already exited.
            let _ = process.kill();
            let _ = process.wait();
        }
    }

    fn status(&mut self) -> PlayerStatus {
        let Some(process) = self.process.as_mut() else {
            return PlayerStatus::Idle;
        };
        match process.try_wait() {
            Ok(None) => PlayerStatus::Playing,
            Ok(Some(exit)) if exit.success() => PlayerStatus::Finished,
            _ => PlayerStatus::Failed,
        }
    }
}

impl Drop for MpvPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}
