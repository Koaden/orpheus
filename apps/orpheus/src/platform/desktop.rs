//! Desktop adapters: yt-dlp processes and mpv.

use orpheus_application::{
    DownloadTracks, FallbackLyrics, LocalFirst, Ports, ReadLyrics, Session as ApplicationSession,
};
use orpheus_domain::DeviceKind;
use orpheus_infrastructure::{
    DownloadFolder, LrclibLyricsSource, MpvAudioPlayer, SqliteLibrary, SystemRandomness,
    YouTubeLyricsSource, YtDlp,
};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, RunEvent, Wry};

use crate::commands::{self, Shared};
use crate::platform;

/// LRCLIB, then what `YouTube` Music attaches to the video.
type LyricsSources = FallbackLyrics<LrclibLyricsSource, YouTubeLyricsSource>;

pub struct Desktop;

impl Ports for Desktop {
    type Catalog = YtDlp;
    type Resolver = LocalFirst<YtDlp, SqliteLibrary>;
    type Player = MpvAudioPlayer;
    type Randomness = SystemRandomness;
    type Library = SqliteLibrary;
}

pub type Session = ApplicationSession<Desktop>;

/// Asked outside the session, which a slow answer would hold up.
pub type Catalog = YtDlp;

pub type Downloads = DownloadTracks<DownloadFolder, LyricsSources, SqliteLibrary>;

/// Asked outside the session too.
pub type LyricsReader = ReadLyrics<LyricsSources, SqliteLibrary>;

pub fn volume(session: &Session) -> Option<u8> {
    Some(session.play_track().volume().percent())
}

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("platform")
        .setup(|app, _| {
            let youtube = YtDlp::start()?;
            let player = MpvAudioPlayer::default();
            let history = platform::history(app)?;
            let folder = platform::download_folder(app)?;
            let files = youtube.clone().downloading_into(folder);
            let lyrics =
                FallbackLyrics::new(youtube.lyrics_source(), youtube.video_lyrics_source());
            app.manage(ReadLyrics::new(lyrics.clone(), history.clone()));
            app.manage(DownloadTracks::new(files, lyrics, history.clone()));
            let resolver = LocalFirst::new(youtube.clone(), history.clone());
            app.manage(youtube.clone());
            let mut session =
                Session::new(youtube, resolver, player, SystemRandomness, history.clone());
            // The full volume of the first launch is no reason not to start.
            if let Err(error) = session.restore_volume() {
                log::warn!("volume not restored: {error}");
            }
            commands::open(app, session);
            commands::sync::open(app, history, DeviceKind::Computer);
            Ok(())
        })
        // mpv is its own process, and exiting does not drop the player that kills it.
        .on_event(|app, event| {
            if let RunEvent::Exit = event {
                // Too late to tell anyone: the listen held is recorded next time.
                if let Err(error) = app.state::<Shared>().lock().close() {
                    log::warn!("last listen not recorded: {error}");
                }
            }
        })
        .build()
}
