//! Same adapters as the CLI: yt-dlp processes and mpv.

use orpheus_application::Listening;
use orpheus_infrastructure::{MpvPlayer, SystemRandom, YtDlp};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, RunEvent, Wry};

use crate::commands::{self, Shared};

pub type Session = Listening<YtDlp, YtDlp, MpvPlayer, SystemRandom>;

pub fn volume(session: &Session) -> Option<u8> {
    Some(session.volume().percent())
}

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("platform")
        .setup(|app, _| {
            let youtube = YtDlp::start()?;
            let player = MpvPlayer::default();
            let session = Listening::new(youtube.clone(), youtube, player, SystemRandom);
            commands::open(app, session);
            Ok(())
        })
        // mpv is its own process, and exiting does not drop the player that kills it.
        .on_event(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<Shared>().lock().stop();
            }
        })
        .build()
}
