use std::time::Duration;

use orpheus_domain::{DeviceId, DeviceKind, Elsewhere, Playback, QueueSnapshot};
use orpheus_tests::track;

fn playback(id: &str, playing: bool) -> Playback {
    Playback {
        queue: QueueSnapshot::of(track(id)),
        position: Duration::from_secs(70),
        playing,
    }
}

fn device(id: &str, playback: Playback) -> Elsewhere {
    Elsewhere {
        device: DeviceId::new(id),
        kind: DeviceKind::Phone,
        playback,
    }
}

#[test]
fn offers_the_device_that_plays() {
    let others = [
        device("paused", playback("a", false)),
        device("playing", playback("b", true)),
    ];

    let offered = Elsewhere::offered(false, &others);

    assert_eq!(Some(&others[1]), offered);
}

#[test]
fn offers_nothing_while_this_device_plays() {
    let others = [device("phone", playback("b", true))];

    assert_eq!(None, Elsewhere::offered(true, &others));
}

#[test]
fn offers_nothing_when_the_others_are_paused() {
    let others = [device("phone", playback("b", false))];

    assert_eq!(None, Elsewhere::offered(false, &others));
}
