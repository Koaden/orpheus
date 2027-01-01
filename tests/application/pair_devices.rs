use std::error::Error;

use orpheus_application::{SyncDevices, SyncDevicesError};
use orpheus_domain::{DeviceKind, PairingCode, SyncError, SyncKey, SyncMessage};

use crate::fakes::{MemoryEvents, ScriptedNetwork, device, event, hello};

fn devices(
    network: &ScriptedNetwork,
    library: &MemoryEvents,
) -> SyncDevices<ScriptedNetwork, MemoryEvents> {
    SyncDevices::new(network.clone(), library.clone(), DeviceKind::Computer)
}

fn phone_saying() -> [SyncMessage; 2] {
    [
        hello("phone", &[]),
        SyncMessage::Events(vec![event("phone", 1)]),
    ]
}

#[test]
fn pairs_with_the_device_showing_the_code_and_syncs_with_it() -> Result<(), Box<dyn Error>> {
    let library = MemoryEvents::default();
    let network = ScriptedNetwork::default().called_by("phone", phone_saying());
    network.shown.replace(PairingCode::parse("123456"));

    let synced = devices(&network, &library).join_pairing("123 456", None)?;

    let paired = library.paired.borrow();
    assert_eq!(device("phone"), paired[0].id);
    assert_eq!(DeviceKind::Phone, paired[0].kind);
    assert_eq!(SyncKey([2; 32]), paired[0].key);
    assert_eq!(1, synced.received);
    Ok(())
}

#[test]
fn pairs_with_the_device_the_code_shown_is_typed_on() -> Result<(), Box<dyn Error>> {
    let library = MemoryEvents::default();
    let network = ScriptedNetwork::default().called_by("phone", phone_saying());
    let code = PairingCode::parse("123456").ok_or("a code")?;

    let (_, failure) = devices(&network, &library).offer_pairing(&code, None);

    assert!(failure.is_none());
    assert_eq!(Some(code), *network.shown.borrow());
    assert_eq!(device("phone"), library.paired.borrow()[0].id);
    Ok(())
}

#[test]
fn pairs_with_no_one_on_a_wrong_code() {
    let library = MemoryEvents::default();
    let network = ScriptedNetwork::default().called_by("phone", phone_saying());
    network.shown.replace(PairingCode::parse("123456"));

    let joined = devices(&network, &library).join_pairing("654321", None);

    assert!(matches!(
        joined,
        Err(SyncDevicesError::Sync(SyncError::Refused))
    ));
    assert!(library.paired.borrow().is_empty());
}
