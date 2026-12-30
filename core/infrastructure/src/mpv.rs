use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use orpheus_domain::{
    AudioPlayer, PlayerError, PlayerStatus, StreamUrl, Track, Volume, VolumeControl,
};
use serde_json::{Value, json};

/// Windows error: the pipe is still serving the previous command.
const PIPE_BUSY: i32 = 231;
const PIPE_ATTEMPTS: u32 = 300;
const PIPE_RETRY_DELAY: Duration = Duration::from_millis(10);
/// mpv also writes its events on the pipe: how many lines to look through for an answer.
const ANSWER_LINES: usize = 100;
const ANSWER_TIMEOUT: Duration = Duration::from_millis(200);

/// One mpv process per track, controlled through its named pipe (Windows).
pub struct MpvAudioPlayer {
    program: String,
    leading_args: Vec<String>,
    process: Option<Child>,
    pipe: String,
    volume: Volume,
}

impl Default for MpvAudioPlayer {
    fn default() -> Self {
        Self::with_command("mpv", Vec::new())
    }
}

impl MpvAudioPlayer {
    /// Runs another program in place of mpv, given `leading_args` before mpv's own.
    pub fn with_command(program: impl Into<String>, leading_args: Vec<String>) -> Self {
        static PLAYERS: AtomicUsize = AtomicUsize::new(0);
        let player = PLAYERS.fetch_add(1, Ordering::Relaxed);
        Self {
            program: program.into(),
            leading_args,
            process: None,
            pipe: format!(r"\\.\pipe\orpheus-mpv-{}-{player}", std::process::id()),
            volume: Volume::default(),
        }
    }

    fn send(&self, command: Value) -> Result<(), PlayerError> {
        self.write(format!("{}\n", json!({ "command": command })).as_bytes())
            .map_err(|error| PlayerError(format!("cannot reach mpv: {error}")))
    }

    fn write(&self, message: &[u8]) -> io::Result<()> {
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

    /// Asked again soon enough: no retry while mpv is not ready to answer.
    fn property(&self, name: &str) -> Option<Value> {
        let mut pipe = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.pipe)
            .ok()?;
        let request = json!({"command": ["get_property", name], "request_id": 1});
        pipe.write_all(format!("{request}\n").as_bytes()).ok()?;
        // Read aside: an mpv that stops answering must not hold the caller.
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || sender.send(answer(pipe)));
        receiver.recv_timeout(ANSWER_TIMEOUT).ok().flatten()
    }

    fn require_track(&mut self) -> Result<(), PlayerError> {
        if self.status() != PlayerStatus::Playing {
            return Err(PlayerError("nothing is playing".into()));
        }
        Ok(())
    }
}

fn answer(pipe: File) -> Option<Value> {
    BufReader::new(pipe)
        .lines()
        .take(ANSWER_LINES)
        .map_while(Result::ok)
        .filter_map(|line| serde_json::from_str::<Value>(&line).ok())
        .find(|answer| answer["request_id"] == 1)
        .map(|mut answer| answer["data"].take())
}

/// The pipe does not exist yet while mpv starts, and is busy right after a command.
fn is_not_ready(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(PIPE_BUSY)
}

impl AudioPlayer for MpvAudioPlayer {
    fn play(&mut self, _track: &Track, url: &StreamUrl, from: Duration) -> Result<(), PlayerError> {
        self.stop();
        let process = Command::new(&self.program)
            .args(&self.leading_args)
            .args(["--no-video", "--no-terminal", "--ytdl=no"])
            .arg(format!("--input-ipc-server={}", self.pipe))
            .arg(format!("--volume={}", self.volume.percent()))
            .arg(format!("--start={}", from.as_secs_f64()))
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
        self.require_track()?;
        self.send(json!(["cycle", "pause"]))
    }

    fn paused(&self) -> Option<bool> {
        self.property("pause")?.as_bool()
    }

    fn stop(&mut self) {
        if let Some(mut process) = self.process.take() {
            // Both fail only when mpv has already exited.
            if let Err(error) = process.kill().and_then(|()| process.wait().map(drop)) {
                log::debug!("mpv already gone: {error}");
            }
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

    fn position(&mut self) -> Option<Duration> {
        self.require_track().ok()?;
        let seconds = self.property("time-pos")?.as_f64()?;
        Duration::try_from_secs_f64(seconds).ok()
    }

    fn seek(&mut self, position: Duration) -> Result<(), PlayerError> {
        self.require_track()?;
        self.send(json!(["seek", position.as_secs_f64(), "absolute"]))
    }
}

impl VolumeControl for MpvAudioPlayer {
    fn volume(&self) -> Volume {
        self.volume
    }

    fn set_volume(&mut self, volume: Volume) -> Result<(), PlayerError> {
        self.volume = volume;
        if self.status() != PlayerStatus::Playing {
            return Ok(());
        }
        self.send(json!(["set_property", "volume", volume.percent()]))
    }
}

impl Drop for MpvAudioPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}
