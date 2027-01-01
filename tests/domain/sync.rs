use orpheus_domain::{DeviceId, PairingCode, VersionVector};
use orpheus_tests::AlwaysFirst;

#[test]
fn holds_every_event_up_to_the_last_one_of_a_device() {
    let phone = DeviceId::new("phone");
    let known: VersionVector = [(phone.clone(), 3), (phone.clone(), 2)]
        .into_iter()
        .collect();

    assert!(known.covers(&phone, 3));
    assert!(!known.covers(&phone, 4));
    assert!(!known.covers(&DeviceId::new("computer"), 1));
}

#[test]
fn draws_a_code_of_six_digits() {
    let code = PairingCode::draw(&mut AlwaysFirst);

    assert_eq!("000000", code.as_str());
}

#[test]
fn reads_a_code_typed_with_spaces_and_nothing_else() {
    let typed = PairingCode::parse(" 012 345 ");

    assert_eq!(Some("012345"), typed.as_ref().map(PairingCode::as_str));
    assert_eq!(None, PairingCode::parse("12345"));
    assert_eq!(None, PairingCode::parse("12345a"));
}
