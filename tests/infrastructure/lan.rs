//! Two devices on this machine. Each test has ports of its own.

use std::error::Error;
use std::thread;
use std::time::Duration;

use orpheus_domain::{
    DeviceId, DeviceKind, Event, PairedDevice, PairingCode, PeerChannel, PeerNetwork, Playback,
    QueueSnapshot, SyncError, SyncKey, SyncMessage, VersionVector,
};
use orpheus_infrastructure::{LanPeerNetwork, Reach};
use orpheus_tests::track;

type Outcome = Result<(), Box<dyn Error>>;

fn device(name: &str, first_port: u16) -> Result<LanPeerNetwork, Box<dyn Error>> {
    let reach = Reach {
        ports: first_port..=first_port + 3,
        broadcast: false,
    };
    Ok(LanPeerNetwork::start(&DeviceId::new(name), reach)?)
}

fn paired(name: &str, key: u8) -> PairedDevice {
    PairedDevice {
        id: DeviceId::new(name),
        kind: DeviceKind::Computer,
        key: SyncKey([key; 32]),
        synced: None,
    }
}

fn code(digits: &str) -> Result<PairingCode, &'static str> {
    PairingCode::parse(digits).ok_or("not a code")
}

/// Longer than one Noise frame.
fn long_message() -> SyncMessage {
    SyncMessage::Events(vec![Event {
        device: DeviceId::new("pc"),
        seq: 1,
        stamp: 1,
        kind: "picked".into(),
        payload: "x".repeat(200_000),
    }])
}

#[test]
fn pairs_two_devices_given_the_same_code_and_lets_them_talk() -> Outcome {
    let (pc, phone) = (device("pc", 48100)?, device("phone", 48100)?);
    let shown = code("123456")?;
    let offering = thread::spawn(move || {
        let (mut channel, key) = pc.offer_pairing(&shown)?;
        let heard = channel.receive()?;
        channel.send(&heard)?;
        Ok::<_, SyncError>(key)
    });

    let (mut channel, key) = phone.join_pairing(&code("123456")?)?;
    channel.send(&long_message())?;
    let echoed = channel.receive()?;

    assert_eq!(long_message(), echoed);
    assert_eq!(offering.join().map_err(|_| "offering panicked")??, key);
    Ok(())
}

#[test]
fn carries_what_is_on_a_player() -> Outcome {
    let (pc, phone) = (device("pc", 48150)?, device("phone", 48150)?);
    let greeting = SyncMessage::Hello {
        protocol: 1,
        device: DeviceId::new("phone"),
        kind: DeviceKind::Phone,
        known: VersionVector::default(),
        playback: Some(Playback {
            queue: QueueSnapshot::of(track("a")),
            position: Duration::from_millis(1500),
            playing: true,
        }),
    };
    let shown = code("123456")?;
    let offering = thread::spawn(move || {
        let (mut channel, _) = pc.offer_pairing(&shown)?;
        channel.receive()
    });

    let (mut channel, _) = phone.join_pairing(&code("123456")?)?;
    channel.send(&greeting)?;

    let heard = offering.join().map_err(|_| "offering panicked")??;
    assert_eq!(greeting, heard);
    Ok(())
}

#[test]
fn carries_the_requests_for_a_player() -> Outcome {
    let (pc, phone) = (device("pc", 48160)?, device("phone", 48160)?);
    let playback = Playback {
        queue: QueueSnapshot::of(track("a")),
        position: Duration::from_millis(1500),
        playing: true,
    };
    let asked = [
        SyncMessage::HandOver,
        SyncMessage::HandedOver(Some(playback.clone())),
        SyncMessage::Play(playback),
        SyncMessage::Playing,
        SyncMessage::Unpair,
    ];
    let shown = code("123456")?;
    let offering = thread::spawn(move || {
        let (mut channel, _) = pc.offer_pairing(&shown)?;
        (0..5)
            .map(|_| channel.receive())
            .collect::<Result<Vec<_>, _>>()
    });

    let (mut channel, _) = phone.join_pairing(&code("123456")?)?;
    for message in &asked {
        channel.send(message)?;
    }

    let heard = offering.join().map_err(|_| "offering panicked")??;
    assert_eq!(asked.to_vec(), heard);
    Ok(())
}

#[test]
fn refuses_on_both_sides_a_device_given_another_code() -> Outcome {
    let (pc, phone) = (device("pc", 48110)?, device("phone", 48110)?);
    let shown = code("123456")?;
    let offering = thread::spawn(move || pc.offer_pairing(&shown).map(|_| ()));

    let joined = phone.join_pairing(&code("654321")?).map(|_| ());

    assert_eq!(Err(SyncError::Refused), joined);
    let offered = offering.join().map_err(|_| "offering panicked")?;
    assert_eq!(Err(SyncError::Refused), offered);
    Ok(())
}

#[test]
fn pairs_with_the_other_device_while_its_own_code_is_still_shown() -> Outcome {
    let (pc, phone) = (device("pc", 48170)?, device("phone", 48170)?);
    let shown = code("123456")?;
    let offering = thread::spawn(move || pc.offer_pairing(&shown).map(|(_, key)| key));
    let (own, own_code) = (phone.clone(), code("999999")?);
    let waiting = thread::spawn(move || own.offer_pairing(&own_code).map(|_| ()));
    thread::sleep(Duration::from_millis(300));

    let (_, key) = phone.join_pairing(&code("123456")?)?;

    assert_eq!(offering.join().map_err(|_| "offering panicked")??, key);
    let closed = waiting.join().map_err(|_| "waiting panicked")?;
    assert_eq!(Err(SyncError::Unreachable), closed);
    Ok(())
}

#[test]
fn finds_a_paired_device_and_talks_under_the_shared_key() -> Outcome {
    let (pc, phone) = (device("pc", 48120)?, device("phone", 48120)?);
    let answering = thread::spawn(move || {
        let key_of = |_: &DeviceId| Some(SyncKey([7; 32]));
        let (caller, mut channel) = pc.accept(pc.wait_for_call()?, &key_of)?;
        let heard = channel.receive()?;
        channel.send(&heard)?;
        Ok::<_, SyncError>(caller)
    });

    let mut channel = phone
        .connect(&DeviceId::new("phone"), &paired("pc", 7))?
        .ok_or("the pc did not answer")?;
    channel.send(&long_message())?;

    assert_eq!(long_message(), channel.receive()?);
    let caller = answering.join().map_err(|_| "answering panicked")??;
    assert_eq!(DeviceId::new("phone"), caller);
    Ok(())
}

#[test]
fn refuses_a_device_it_has_forgotten() -> Outcome {
    let (pc, phone) = (device("pc", 48130)?, device("phone", 48130)?);
    let answering = thread::spawn(move || {
        let incoming = pc.wait_for_call()?;
        pc.accept(incoming, &|_| None).map(|_| ())
    });

    let connected = phone
        .connect(&DeviceId::new("phone"), &paired("pc", 7))
        .map(|_| ());

    assert_eq!(Err(SyncError::Refused), connected);
    let answered = answering.join().map_err(|_| "answering panicked")?;
    assert_eq!(Err(SyncError::Refused), answered);
    Ok(())
}

#[test]
fn tells_a_device_that_is_not_around() -> Outcome {
    let phone = device("phone", 48140)?;

    let connected = phone.connect(&DeviceId::new("phone"), &paired("pc", 7))?;

    assert!(connected.is_none());
    Ok(())
}
