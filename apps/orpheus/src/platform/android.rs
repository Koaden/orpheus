//! yt-dlp runs in the Python embedded by Chaquopy, audio goes through ExoPlayer.
//! Both live in `OrpheusPlugin.kt`.

use orpheus_application::Listening;
use orpheus_domain::{AudioPlayer, PlayerError, PlayerStatus, StreamUrl};
use orpheus_infrastructure::{SystemRandom, YtDlp, YtDlpBridge, read_answer};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tauri::Wry;
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};

use crate::commands;

pub type Session = Listening<YtDlp<Native>, YtDlp<Native>, ExoPlayer, SystemRandom>;

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("platform")
        .setup(|app, api| {
            let native =
                Native(api.register_android_plugin("app.orpheus.player", "OrpheusPlugin")?);
            let youtube = YtDlp::with_bridge(native.clone());
            let player = ExoPlayer(native);
            let session = Listening::new(youtube.clone(), youtube, player, SystemRandom);
            commands::open(app, session);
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

pub struct ExoPlayer(Native);

impl ExoPlayer {
    fn send(&self, command: &str, arguments: Value) -> Result<(), PlayerError> {
        self.0
            .call::<Value>(command, arguments)
            .map(drop)
            .map_err(PlayerError)
    }
}

#[derive(Deserialize)]
struct Status {
    status: String,
}

impl AudioPlayer for ExoPlayer {
    fn play(&mut self, url: &StreamUrl) -> Result<(), PlayerError> {
        self.send("play", json!({"url": url.0}))
    }

    fn toggle_pause(&mut self) -> Result<(), PlayerError> {
        self.send("togglePause", json!({}))
    }

    fn stop(&mut self) {
        // Nothing to do about a player that cannot even be stopped.
        let _ = self.send("stop", json!({}));
    }

    fn status(&mut self) -> PlayerStatus {
        match self.0.call::<Status>("status", json!({})) {
            Ok(Status { status }) => match status.as_str() {
                "playing" => PlayerStatus::Playing,
                "finished" => PlayerStatus::Finished,
                "failed" => PlayerStatus::Failed,
                _ => PlayerStatus::Idle,
            },
            Err(_) => PlayerStatus::Idle,
        }
    }
}
