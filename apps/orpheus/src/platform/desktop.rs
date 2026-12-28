//! Same adapters as the CLI: yt-dlp processes and mpv.

use orpheus_application::Session as ApplicationSession;
use orpheus_infrastructure::{MpvAudioPlayer, SystemRandomness, YtDlp};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, RunEvent, Wry};

use crate::commands::{self, Shared};

pub type Session = ApplicationSession<YtDlp, YtDlp, MpvAudioPlayer, SystemRandomness>;

pub fn volume(session: &Session) -> Option<u8> {
    Some(session.play_track.volume().percent())
}

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("platform")
        .setup(|app, _| {
            let youtube = YtDlp::start()?;
            let player = MpvAudioPlayer::default();
            let session = Session::new(youtube.clone(), youtube, player, SystemRandomness);
            commands::open(app, session);
            Ok(())
        })
        // mpv is its own process, and exiting does not drop the player that kills it.
        .on_event(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<Shared>().lock().play_track.stop();
            }
        })
        .build()
}
