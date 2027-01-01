//! yt-dlp runs in the Python embedded by Chaquopy, audio goes through `ExoPlayer`.
//! Both are reached through `OrpheusPlugin.kt`.

use std::thread;
use std::time::Duration;

use orpheus_application::{
    DownloadTracks, FallbackLyrics, LocalFirst, Ports, Problem, ReadLyrics,
    Session as ApplicationSession,
};
use orpheus_domain::{AudioPlayer, DeviceKind, PlayerError, PlayerStatus, StreamUrl, Track};
use orpheus_infrastructure::{
    DownloadFolder, LrclibLyricsSource, SqliteLibrary, SystemRandomness, YouTubeLyricsSource,
    YtDlp, YtDlpBridge, read_answer,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tauri::ipc::Channel;
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{AppHandle, Manager, Wry};

use crate::commands;
use crate::failure::Failure;
use crate::platform;

/// LRCLIB, then what `YouTube` Music attaches to the video.
type LyricsSources = FallbackLyrics<LrclibLyricsSource<Native>, YouTubeLyricsSource<Native>>;

pub struct Phone;

impl Ports for Phone {
    type Catalog = YtDlp<Native>;
    type Resolver = LocalFirst<YtDlp<Native>, SqliteLibrary>;
    type Player = ExoAudioPlayer;
    type Randomness = SystemRandomness;
    type Library = SqliteLibrary;
}

pub type Session = ApplicationSession<Phone>;

/// Asked outside the session, which a slow answer would hold up.
pub type Catalog = YtDlp<Native>;

pub type Downloads = DownloadTracks<DownloadFolder<Native>, LyricsSources, SqliteLibrary>;

/// Asked outside the session too.
pub type LyricsReader = ReadLyrics<LyricsSources, SqliteLibrary>;

/// The buttons of the phone set the volume: the app has none of its own.
pub fn volume(_session: &Session) -> Option<u8> {
    None
}

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("platform")
        .setup(|app, api| {
            let native =
                Native(api.register_android_plugin("app.orpheus.player", "OrpheusPlugin")?);
            let youtube = YtDlp::with_bridge(native.clone());
            let player = ExoAudioPlayer(native.clone());
            let history = platform::history(app)?;
            let folder = platform::download_folder(app)?;
            let files = youtube.clone().downloading_into(folder);
            let lyrics =
                FallbackLyrics::new(youtube.lyrics_source(), youtube.video_lyrics_source());
            app.manage(ReadLyrics::new(lyrics.clone(), history.clone()));
            app.manage(DownloadTracks::new(files, lyrics, history.clone()));
            let resolver = LocalFirst::new(youtube.clone(), history.clone());
            app.manage(youtube.clone());
            let session =
                Session::new(youtube, resolver, player, SystemRandomness, history.clone());
            commands::open(app, session);
            commands::sync::open(app, history, DeviceKind::Phone);
            let app = app.clone();
            thread::spawn(move || watch_skips(app, &native));
            Ok(())
        })
        .build()
}

/// The Kotlin side. A call blocks: never make one from the main thread.
#[derive(Clone)]
pub struct Native(PluginHandle<Wry>);

impl Native {
    fn call<T: DeserializeOwned>(&self, command: &str, arguments: Value) -> Result<T, String> {
        self.0
            .run_mobile_plugin(command, arguments)
            .map_err(|error| error.to_string())
    }
}

/// The buttons of the notification and the lock screen that need the queue.
#[derive(Deserialize)]
#[serde(tag = "to", rename_all = "lowercase")]
enum Skip {
    Next,
    Previous,
}

fn watch_skips(app: AppHandle, native: &Native) {
    let page = app.clone();
    let on_skip = Channel::<Value>::new(move |message| {
        let skip = message.deserialize::<Skip>()?;
        let app = page.clone();
        // Called on the main thread, which the player needs to start a track.
        thread::spawn(move || match skip {
            Skip::Next => commands::drive(&app, Session::play_next),
            Skip::Previous => commands::drive(&app, Session::previous),
        });
        Ok(())
    });
    if let Err(error) = native.call::<Value>("watchSkips", json!({"onSkip": on_skip})) {
        let detail = format!("no media buttons: {error}");
        commands::emit(&app, "problem", Failure::new(Problem::Other, detail));
    }
}

#[derive(Deserialize)]
struct Line {
    answer: String,
}

impl YtDlpBridge for Native {
    fn ask(&self, request: &Value) -> Result<Value, String> {
        let line: Line = self.call("ask", json!({"request": request.to_string()}))?;
        read_answer(&line.answer)
    }
}

pub struct ExoAudioPlayer(Native);

impl ExoAudioPlayer {
    fn send(&self, command: &str, arguments: Value) -> Result<(), PlayerError> {
        self.0
            .call::<Value>(command, arguments)
            .map(drop)
            .map_err(PlayerError)
    }

    fn send_or_log(&self, command: &str) {
        if let Err(error) = self.send(command, json!({})) {
            log::warn!("{command} failed: {error}");
        }
    }

    /// Asked at every tick, so a failure stays out of the log unless debugging.
    fn ask<T: serde::de::DeserializeOwned>(&self, question: &str) -> Option<T> {
        self.0
            .call(question, json!({}))
            .map_err(|error| log::debug!("{question} failed: {error}"))
            .ok()
    }
}

#[derive(Deserialize)]
struct Position {
    milliseconds: Option<u64>,
}

#[derive(Deserialize)]
struct Status {
    status: String,
    paused: bool,
}

impl AudioPlayer for ExoAudioPlayer {
    fn play(&mut self, track: &Track, url: &StreamUrl, from: Duration) -> Result<(), PlayerError> {
        let shown = json!({"url": url.0, "title": track.title, "artist": track.artist, "cover": track.cover, "from": u64::try_from(from.as_millis()).unwrap_or(u64::MAX)});
        self.send("play", shown)
    }

    fn toggle_pause(&mut self) -> Result<(), PlayerError> {
        self.send("togglePause", json!({}))
    }

    fn paused(&self) -> Option<bool> {
        let status: Status = self.ask("status")?;
        Some(status.paused)
    }

    fn stop(&mut self) {
        // Nothing to do about a player that cannot even be stopped.
        self.send_or_log("stop");
    }

    fn interrupt(&mut self) {
        self.send_or_log("interrupt");
    }

    fn status(&mut self) -> PlayerStatus {
        match self.ask::<Status>("status") {
            Some(Status { status, .. }) => match status.as_str() {
                "playing" => PlayerStatus::Playing,
                "finished" => PlayerStatus::Finished,
                "failed" => PlayerStatus::Failed,
                _ => PlayerStatus::Idle,
            },
            None => PlayerStatus::Idle,
        }
    }

    fn position(&mut self) -> Option<Duration> {
        let position: Position = self.ask("position")?;
        position.milliseconds.map(Duration::from_millis)
    }

    fn seek(&mut self, position: Duration) -> Result<(), PlayerError> {
        let milliseconds = u64::try_from(position.as_millis()).unwrap_or(u64::MAX);
        self.send("seek", json!({"milliseconds": milliseconds}))
    }
}
