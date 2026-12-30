//! Desktop adapters: yt-dlp processes and mpv.

use orpheus_application::Session as ApplicationSession;
use orpheus_infrastructure::{MpvAudioPlayer, SqliteLibrary, SystemRandomness, YtDlp};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, RunEvent, Wry};

use crate::commands::{self, Shared};
use crate::platform;

pub type Session =
    ApplicationSession<YtDlp, YtDlp, MpvAudioPlayer, SystemRandomness, SqliteLibrary>;

pub fn volume(session: &Session) -> Option<u8> {
    Some(session.play_track.volume().percent())
}

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("platform")
        .setup(|app, _| {
            let youtube = YtDlp::start()?;
            let player = MpvAudioPlayer::default();
            let history = platform::history(app)?;
            let mut session =
                Session::new(youtube.clone(), youtube, player, SystemRandomness, history);
            // The full volume of the first launch is no reason not to start.
            let _ = session.restore_volume();
            commands::open(app, session);
            Ok(())
        })
        // mpv is its own process, and exiting does not drop the player that kills it.
        .on_event(|app, event| {
            if let RunEvent::Exit = event {
                // Too late to tell anyone: the listen held is recorded next time.
                let _ = app.state::<Shared>().lock().close();
            }
        })
        .build()
}
