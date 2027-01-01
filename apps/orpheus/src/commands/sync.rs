//! Pairing with other devices, and the exchanges with them: those asked for, and those
//! that happen by themselves while the app is open.

use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use orpheus_application::{Problem, SessionError, SyncDevices, SyncDevicesError, Synced};
use orpheus_domain::{
    DeviceId, DeviceKind, DeviceRegistry, EventLog, PairingCode, Playback, PlayerControl,
    PlaylistId, SyncError, TrackId, VersionVector,
};
use orpheus_infrastructure::{LanPeerNetwork, Reach, SqliteLibrary, SystemRandomness};
use tauri::{AppHandle, Manager, Runtime, State};

use super::{Shared, downloads, emit};
use crate::failure::Failure;
use crate::platform::Session;
use crate::view::{AroundView, DeviceView, OfferView, View};

type Devices = SyncDevices<LanPeerNetwork, SqliteLibrary>;

/// None where the network could not be listened to.
pub struct Sync(Option<Devices>);

impl Sync {
    fn devices(&self) -> Result<Devices, Failure> {
        self.0
            .clone()
            .ok_or_else(|| Failure::new(Problem::Other, "sync did not start"))
    }
}

/// The callers answered at once: more are hung up on.
const CALLS_AT_ONCE: usize = 8;
/// How often this device looks for something to tell.
const TICK: Duration = Duration::from_secs(1);
/// Spares the processor where listening keeps failing.
const AFTER_FAILURE: Duration = Duration::from_secs(1);

/// The proposal last told to the page.
#[derive(Default)]
pub struct Offered(Mutex<Option<OfferView>>);

/// What the others should hear of at once.
#[derive(PartialEq)]
struct News {
    changes: Option<VersionVector>,
    track: Option<TrackId>,
    playing: bool,
}

impl News {
    fn read<R: Runtime>(app: &AppHandle<R>, library: &SqliteLibrary) -> Self {
        let shared = app.state::<Shared>();
        let session = shared.lock();
        Self {
            changes: library.known().ok(),
            track: session
                .play_track()
                .current()
                .map(|track| track.id().clone()),
            playing: session.playing(),
        }
    }
}

/// Answers the paired devices, and calls them as soon as there is news.
pub fn open<R: Runtime>(app: &AppHandle<R>, library: SqliteLibrary, kind: DeviceKind) {
    // No network is no reason not to start.
    let devices = start(library.clone(), kind)
        .map_err(|error| log::warn!("sync not started: {error}"))
        .ok();
    app.manage(Sync(devices.clone()));
    app.manage(Offered::default());
    let Some(devices) = devices else { return };
    let (answering, on_call) = (app.clone(), devices.clone());
    thread::spawn(move || answer_calls(&answering, &on_call));
    let app = app.clone();
    thread::spawn(move || call_on_news(&app, &library, &devices));
}

fn call_on_news<R: Runtime>(app: &AppHandle<R>, library: &SqliteLibrary, devices: &Devices) {
    let mut told: Option<(News, Instant, Duration)> = None;
    loop {
        let news = News::read(app, library);
        let due = told
            .as_ref()
            .is_none_or(|(last, at, pause)| *last != news || at.elapsed() >= *pause);
        if due {
            // A failure is logged: telling it every few seconds would only annoy.
            let (synced, _told) = sync_round(app, devices);
            told = Some((news, Instant::now(), synced.pause()));
        }
        propose(app, devices);
        thread::sleep(TICK);
    }
}

/// Tells the page which other device to propose, when that changes.
fn propose<R: Runtime>(app: &AppHandle<R>, devices: &Devices) {
    let playing = app.state::<Shared>().lock().playing();
    let offer = devices.offered(playing).as_ref().map(OfferView::from);
    let offered = app.state::<Offered>();
    let mut offered = offered.0.lock().unwrap_or_else(PoisonError::into_inner);
    if *offered != offer {
        offered.clone_from(&offer);
        emit(app, "offer", offer);
    }
}

fn start(library: SqliteLibrary, kind: DeviceKind) -> Result<Devices, Box<dyn std::error::Error>> {
    let network = LanPeerNetwork::start(&library.own_device()?, Reach::local_network())?;
    Ok(SyncDevices::new(network, library, kind))
}

fn answer_calls<R: Runtime>(app: &AppHandle<R>, devices: &Devices) {
    // Each answer holds a clone of it while it lasts.
    let answering = Arc::new(());
    loop {
        match devices.wait_for_call() {
            Ok(incoming) if Arc::strong_count(&answering) <= CALLS_AT_ONCE => {
                let (app, devices) = (app.clone(), devices.clone());
                let held = Arc::clone(&answering);
                thread::spawn(move || {
                    // Logged, and told by the device which called.
                    let mut player = AskedByPeer(&app);
                    let (_, _told) =
                        exchange(&app, |own| devices.answer(incoming, own, &mut player));
                    propose(&app, &devices);
                    drop(held);
                });
            }
            Ok(_) => log::warn!("call not answered: too many at once"),
            Err(error) => {
                log::warn!("call not answered: {error}");
                thread::sleep(AFTER_FAILURE);
            }
        }
    }
}

fn sync_round<R: Runtime>(app: &AppHandle<R>, devices: &Devices) -> (Synced, Result<(), Failure>) {
    exchange(app, |own| devices.sync(own))
}

fn one(exchanged: Result<Synced, SyncDevicesError>) -> (Synced, Option<SyncDevicesError>) {
    match exchanged {
        Ok(synced) => (synced, None),
        Err(error) => (Synced::default(), Some(error)),
    }
}

/// Runs an exchange, then shows and downloads what it brought.
fn exchange<R: Runtime>(
    app: &AppHandle<R>,
    run: impl FnOnce(Option<&Playback>) -> (Synced, Option<SyncDevicesError>),
) -> (Synced, Result<(), Failure>) {
    let before = {
        let shared = app.state::<Shared>();
        let mut session = shared.lock();
        let kept = session.playlists_on_device();
        kept.and_then(|kept| Ok((kept, session.playback()?)))
    };
    let (kept, own) = match before {
        Ok(before) => before,
        Err(error) => return (Synced::default(), Err(Failure::of(error))),
    };
    let (synced, failure) = run(own.as_ref());
    if synced.reached > 0 {
        emit(app, "devices", ());
    }
    if synced.received > 0 {
        emit(app, "history", ());
    }
    let mut done = failure.map_or(Ok(()), |error| Err(Failure::of(error)));
    if synced.library_changed {
        done = done.and(show_library(app, &kept));
    }
    (synced, done)
}

/// Tells the page the library changed, and downloads what playlists on the device gained.
fn show_library<R: Runtime>(app: &AppHandle<R>, kept: &[PlaylistId]) -> Result<(), Failure> {
    let due = {
        let shared = app.state::<Shared>();
        let mut session = shared.lock();
        emit(app, "changed", View::from(&*session));
        session.downloads_due(kept)
    };
    emit(app, "synced", ());
    downloads::download_in_background(app, due.map_err(Failure::of)?);
    Ok(())
}

/// The session as a paired device drives it.
struct AskedByPeer<'a, R: Runtime>(&'a AppHandle<R>);

impl<R: Runtime> PlayerControl for AskedByPeer<'_, R> {
    fn hand_over(&mut self) -> Result<Option<Playback>, SyncError> {
        on_player(self.0, Session::hand_over)
    }

    fn play(&mut self, playback: &Playback) -> Result<(), SyncError> {
        on_player(self.0, |session| session.pick_up(playback))
    }
}

fn on_player<R: Runtime, T>(
    app: &AppHandle<R>,
    action: impl FnOnce(&mut Session) -> Result<T, SessionError>,
) -> Result<T, SyncError> {
    let shared = app.state::<Shared>();
    let mut session = shared.lock();
    let done = action(&mut session);
    emit(app, "changed", View::from(&*session));
    done.map_err(|error| SyncError::Failed(error.to_string()))
}

fn on_the_player<R: Runtime>(app: &AppHandle<R>) -> Result<Option<Playback>, Failure> {
    let shared = app.state::<Shared>();
    let mut session = shared.lock();
    session.playback().map_err(Failure::of)
}

#[tauri::command(async)]
pub fn offer(offered: State<'_, Offered>) -> Option<OfferView> {
    let offered = offered.0.lock().unwrap_or_else(PoisonError::into_inner);
    offered.clone()
}

#[tauri::command(async)]
pub fn devices_around(sync: State<'_, Sync>) -> Result<Vec<AroundView>, Failure> {
    let around = sync.devices()?.around().map_err(Failure::of)?;
    Ok(around.iter().map(AroundView::from).collect())
}

/// Takes the listening from another device, which pauses.
#[tauri::command(async)]
pub fn listen_here<R: Runtime>(
    app: AppHandle<R>,
    sync: State<'_, Sync>,
    id: String,
) -> Result<(), Failure> {
    let devices = sync.devices()?;
    let own = on_the_player(&app)?;
    let handed = devices
        .listen_here(&DeviceId::new(id), own.as_ref())
        .map_err(Failure::of)?;
    if let Some(playback) = handed {
        let shared = app.state::<Shared>();
        let mut session = shared.lock();
        let picked = session.pick_up(&playback).map_err(Failure::of);
        emit(&app, "changed", View::from(&*session));
        picked?;
    }
    propose(&app, &devices);
    Ok(())
}

/// Gives the listening to another device, then pauses here.
#[tauri::command(async)]
pub fn send_to<R: Runtime>(
    app: AppHandle<R>,
    sync: State<'_, Sync>,
    id: String,
) -> Result<(), Failure> {
    let devices = sync.devices()?;
    let own = on_the_player(&app)?
        .ok_or_else(|| Failure::new(Problem::Other, "nothing to play there"))?;
    devices
        .send_to(&DeviceId::new(id), &own)
        .map_err(Failure::of)?;
    {
        let shared = app.state::<Shared>();
        let mut session = shared.lock();
        let paused = session.hand_over().map_err(Failure::of);
        emit(&app, "changed", View::from(&*session));
        paused?;
    }
    propose(&app, &devices);
    Ok(())
}

#[tauri::command(async)]
pub fn devices(sync: State<'_, Sync>) -> Result<Vec<DeviceView>, Failure> {
    let devices = sync.devices()?.devices().map_err(Failure::of)?;
    Ok(devices.iter().map(DeviceView::from).collect())
}

#[tauri::command(async)]
pub fn pairing_code() -> String {
    PairingCode::draw(&mut SystemRandomness).as_str().to_owned()
}

/// Returns once the code was typed on the other device, or has expired.
#[tauri::command(async)]
pub fn offer_pairing<R: Runtime>(
    app: AppHandle<R>,
    sync: State<'_, Sync>,
    code: &str,
) -> Result<(), Failure> {
    let devices = sync.devices()?;
    let code = PairingCode::parse(code)
        .ok_or_else(|| Failure::new(Problem::Other, "this is no pairing code"))?;
    exchange(&app, |own| devices.offer_pairing(&code, own)).1
}

#[tauri::command(async)]
pub fn cancel_pairing(sync: State<'_, Sync>) -> Result<(), Failure> {
    sync.devices()?.cancel_pairing();
    Ok(())
}

#[tauri::command(async)]
pub fn join_pairing<R: Runtime>(
    app: AppHandle<R>,
    sync: State<'_, Sync>,
    code: &str,
) -> Result<(), Failure> {
    let devices = sync.devices()?;
    exchange(&app, |own| one(devices.join_pairing(code, own))).1
}

#[tauri::command(async)]
pub fn forget_device<R: Runtime>(
    app: AppHandle<R>,
    sync: State<'_, Sync>,
    id: String,
) -> Result<(), Failure> {
    let devices = sync.devices()?;
    devices.forget(&DeviceId::new(id)).map_err(Failure::of)?;
    emit(&app, "devices", ());
    Ok(())
}

#[tauri::command(async)]
pub fn sync_now<R: Runtime>(app: AppHandle<R>, sync: State<'_, Sync>) -> Result<(), Failure> {
    sync_round(&app, &sync.devices()?).1
}
