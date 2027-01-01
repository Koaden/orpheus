use std::error::Error;
use std::time::Duration;

use orpheus_application::{Around, SyncDevices, SyncDevicesError, Synced};
use orpheus_domain::{
    DeviceKind, Playback, QueueSnapshot, SYNC_PROTOCOL, SyncError, SyncMessage, VersionVector,
};
use orpheus_tests::track;

use crate::fakes::{AskedPlayer, MemoryEvents, ScriptedNetwork, device, event, hello, paired};

fn library(peers: &[&str]) -> MemoryEvents {
    let library = MemoryEvents::default();
    library
        .paired
        .borrow_mut()
        .extend(peers.iter().map(|id| paired(id)));
    library
}

fn from_another_version(id: &str) -> SyncMessage {
    SyncMessage::Hello {
        protocol: SYNC_PROTOCOL + 1,
        device: device(id),
        kind: DeviceKind::Phone,
        known: VersionVector::default(),
        playback: None,
    }
}

fn devices(
    network: &ScriptedNetwork,
    library: &MemoryEvents,
) -> SyncDevices<ScriptedNetwork, MemoryEvents> {
    SyncDevices::new(network.clone(), library.clone(), DeviceKind::Computer)
}

fn answer(
    devices: &SyncDevices<ScriptedNetwork, MemoryEvents>,
) -> Result<Synced, SyncDevicesError> {
    let mut player = AskedPlayer::default();
    let (synced, failure) = devices.answer(devices.wait_for_call()?, None, &mut player);
    match failure {
        Some(error) => Err(error),
        None => Ok(synced),
    }
}

fn listening(id: &str, playing: bool) -> Playback {
    Playback {
        queue: QueueSnapshot::of(track(id)),
        position: Duration::ZERO,
        playing,
    }
}

/// The greeting of a phone which has this on its player.
fn hello_with(playback: Playback) -> SyncMessage {
    let mut greeting = hello("phone", &[]);
    if let SyncMessage::Hello { playback: said, .. } = &mut greeting {
        *said = Some(playback);
    }
    greeting
}

#[test]
fn hands_over_the_events_the_other_lacks_and_keeps_the_new_ones() {
    let library = library(&["phone"]);
    library
        .events
        .borrow_mut()
        .extend([event("here", 1), event("here", 2)]);
    let network = ScriptedNetwork::default().around(
        "phone",
        [
            hello("phone", &[event("here", 1), event("phone", 1)]),
            SyncMessage::Events(vec![event("phone", 1)]),
        ],
    );

    let (synced, failure) = devices(&network, &library).sync(None);

    assert!(failure.is_none());
    assert_eq!(
        Synced {
            reached: 1,
            received: 1,
            library_changed: true,
        },
        synced
    );
    assert_eq!(
        Some(&SyncMessage::Events(vec![event("here", 2)])),
        network.sent.borrow().last()
    );
    assert_eq!(vec![device("phone")], *library.synced.borrow());
}

#[test]
fn says_what_is_on_its_player_and_offers_what_another_has() {
    let library = library(&["phone"]);
    let network = ScriptedNetwork::default().around(
        "phone",
        [
            hello_with(listening("b", true)),
            SyncMessage::Events(Vec::new()),
        ],
    );
    let devices = devices(&network, &library);

    devices.sync(Some(&listening("a", false)));

    let offered = devices.offered(false);
    assert!(offered.is_some_and(|offered| offered.playback == listening("b", true)));
    assert!(matches!(
        network.sent.borrow().first(),
        Some(SyncMessage::Hello { playback: Some(said), .. }) if *said == listening("a", false)
    ));
}

#[test]
fn pauses_the_device_it_takes_the_listening_from() -> Result<(), SyncDevicesError> {
    let library = library(&["phone"]);
    let network = ScriptedNetwork::default().around(
        "phone",
        [
            hello_with(listening("b", true)),
            SyncMessage::HandedOver(Some(listening("b", false))),
        ],
    );
    let devices = devices(&network, &library);

    let handed = devices.listen_here(&device("phone"), None)?;

    assert_eq!(Some(listening("b", false)), handed);
    assert_eq!(Some(&SyncMessage::HandOver), network.sent.borrow().last());
    Ok(())
}

#[test]
fn takes_nothing_over_from_a_device_out_of_reach() {
    let library = library(&["phone"]);
    let network = ScriptedNetwork::default().around(
        "phone",
        [
            hello_with(listening("b", false)),
            SyncMessage::Events(Vec::new()),
        ],
    );
    let devices = devices(&network, &library);
    devices.sync(None);

    let handed = devices.listen_here(&device("phone"), None);

    assert!(matches!(
        handed,
        Err(SyncDevicesError::Sync(SyncError::Unreachable))
    ));
}

#[test]
fn has_another_device_play_what_is_here() -> Result<(), SyncDevicesError> {
    let library = library(&["phone"]);
    let network =
        ScriptedNetwork::default().around("phone", [hello("phone", &[]), SyncMessage::Playing]);
    let devices = devices(&network, &library);

    devices.send_to(&device("phone"), &listening("a", false))?;

    assert_eq!(
        Some(&SyncMessage::Play(listening("a", true))),
        network.sent.borrow().last()
    );
    Ok(())
}

#[test]
fn plays_what_a_calling_device_sends() -> Result<(), SyncDevicesError> {
    let library = library(&["phone"]);
    let network = ScriptedNetwork::default().called_by(
        "phone",
        [hello("phone", &[]), SyncMessage::Play(listening("a", true))],
    );
    let devices = devices(&network, &library);
    let mut player = AskedPlayer::default();

    devices.answer(devices.wait_for_call()?, None, &mut player);

    assert_eq!(vec![listening("a", true)], player.played);
    assert_eq!(Some(&SyncMessage::Playing), network.sent.borrow().last());
    Ok(())
}

#[test]
fn gives_its_player_to_a_calling_device_which_goes_on_with_it() -> Result<(), SyncDevicesError> {
    let library = library(&["phone"]);
    let network =
        ScriptedNetwork::default().called_by("phone", [hello("phone", &[]), SyncMessage::HandOver]);
    let devices = devices(&network, &library);
    let mut player = AskedPlayer {
        has: Some(listening("a", false)),
        ..AskedPlayer::default()
    };

    devices.answer(devices.wait_for_call()?, None, &mut player);

    assert_eq!(
        Some(&SyncMessage::HandedOver(Some(listening("a", false)))),
        network.sent.borrow().last()
    );
    let offered = devices.offered(false);
    assert!(offered.is_some_and(|offered| offered.playback == listening("a", true)));
    Ok(())
}

#[test]
fn tells_what_a_caller_brought_even_when_the_answer_is_lost() -> Result<(), SyncDevicesError> {
    let library = library(&["phone"]);
    let network = ScriptedNetwork::default()
        .called_by(
            "phone",
            [
                hello("phone", &[]),
                SyncMessage::Events(vec![event("phone", 1)]),
            ],
        )
        .deaf();
    let devices = devices(&network, &library);
    let mut player = AskedPlayer::default();

    let (synced, failure) = devices.answer(devices.wait_for_call()?, None, &mut player);

    assert!(synced.library_changed);
    assert!(failure.is_some());
    assert!(library.synced.borrow().is_empty());
    Ok(())
}

#[test]
fn tells_which_devices_are_around() -> Result<(), SyncDevicesError> {
    let library = library(&["tablet", "phone"]);
    let network = ScriptedNetwork::default().around(
        "phone",
        [hello("phone", &[]), SyncMessage::Events(Vec::new())],
    );
    let devices = devices(&network, &library);

    devices.sync(None);

    let reached: Vec<bool> = devices
        .around()?
        .iter()
        .map(|one: &Around| one.reached)
        .collect();
    assert_eq!(vec![false, true], reached);
    Ok(())
}

#[test]
fn passes_over_a_device_that_is_not_around() {
    let library = library(&["tablet", "phone"]);
    let network = ScriptedNetwork::default().around(
        "phone",
        [hello("phone", &[]), SyncMessage::Events(Vec::new())],
    );

    let (synced, failure) = devices(&network, &library).sync(None);

    assert!(failure.is_none());
    assert_eq!(1, synced.reached);
}

#[test]
fn syncs_the_others_when_one_runs_another_version() {
    let library = library(&["old", "phone"]);
    let network = ScriptedNetwork::default()
        .around("old", [from_another_version("old")])
        .around(
            "phone",
            [
                hello("phone", &[]),
                SyncMessage::Events(vec![event("phone", 1)]),
            ],
        );

    let (synced, failure) = devices(&network, &library).sync(None);

    assert_eq!(1, synced.received);
    assert!(matches!(
        failure,
        Some(SyncDevicesError::Sync(SyncError::Incompatible))
    ));
}

#[test]
fn takes_nothing_from_a_device_answering_in_another_s_place() {
    let library = library(&["phone"]);
    let network = ScriptedNetwork::default().around(
        "phone",
        [hello("tablet", &[]), SyncMessage::Events(Vec::new())],
    );

    let (synced, failure) = devices(&network, &library).sync(None);

    assert_eq!(0, synced.reached);
    assert!(matches!(
        failure,
        Some(SyncDevicesError::Sync(SyncError::Refused))
    ));
    assert!(library.synced.borrow().is_empty());
}

#[test]
fn answers_a_paired_device_that_calls() -> Result<(), Box<dyn Error>> {
    let library = library(&["phone"]);
    library.events.borrow_mut().push(event("here", 1));
    let network = ScriptedNetwork::default().called_by(
        "phone",
        [
            hello("phone", &[]),
            SyncMessage::Events(vec![event("phone", 1)]),
        ],
    );

    let synced = answer(&devices(&network, &library))?;

    assert_eq!(1, synced.received);
    assert_eq!(
        Some(&SyncMessage::Events(vec![event("here", 1)])),
        network.sent.borrow().last()
    );
    Ok(())
}

#[test]
fn tells_its_version_even_to_one_it_cannot_understand() {
    let library = library(&["old"]);
    let network = ScriptedNetwork::default().called_by("old", [from_another_version("old")]);

    let answered = answer(&devices(&network, &library));

    assert!(answered.is_err());
    assert_eq!(1, network.sent.borrow().len());
}

#[test]
fn refuses_a_forgotten_device() -> Result<(), SyncDevicesError> {
    let library = library(&["phone"]);
    let network = ScriptedNetwork::default().called_by("phone", [hello("phone", &[])]);
    let devices = devices(&network, &library);

    devices.forget(&device("phone"))?;

    assert!(answer(&devices).is_err());
    assert!(network.sent.borrow().is_empty());
    Ok(())
}

#[test]
fn tells_a_device_around_to_unpair_when_forgetting_it() -> Result<(), SyncDevicesError> {
    let library = library(&["phone"]);
    let network = ScriptedNetwork::default().around("phone", [hello("phone", &[])]);

    devices(&network, &library).forget(&device("phone"))?;

    assert_eq!(Some(&SyncMessage::Unpair), network.sent.borrow().last());
    assert!(library.paired.borrow().is_empty());
    Ok(())
}

#[test]
fn forgets_the_caller_which_unpairs() -> Result<(), SyncDevicesError> {
    let library = library(&["phone"]);
    let network =
        ScriptedNetwork::default().called_by("phone", [hello("phone", &[]), SyncMessage::Unpair]);

    answer(&devices(&network, &library))?;

    assert!(library.paired.borrow().is_empty());
    Ok(())
}

#[test]
fn waits_longer_between_rounds_when_no_device_answers() {
    let alone = Synced::default();
    let among_others = Synced {
        reached: 1,
        ..Synced::default()
    };

    assert!(alone.pause() > among_others.pause());
}
