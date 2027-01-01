//! Who is around: a probe is sent to every port a device may listen on, and only the
//! one sought answers, with the port to call.

use std::collections::HashMap;
use std::io::{self, ErrorKind};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use if_addrs::{IfAddr, get_if_addrs};
use orpheus_domain::DeviceId;
use serde::{Deserialize, Serialize};

use super::Reach;

const ATTEMPTS: u32 = 4;
const WAIT: Duration = Duration::from_millis(500);
const DATAGRAM: usize = 512;

/// The port to call to pair, while a code is shown.
pub(super) type PairingPort = Arc<Mutex<Option<u16>>>;

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Sought {
    Device(String),
    Pairing,
}

#[derive(Serialize, Deserialize)]
struct Probe {
    orpheus: Sought,
}

#[derive(Serialize, Deserialize)]
struct Answer {
    orpheus_port: u16,
}

#[derive(Clone)]
pub(super) struct Finder {
    reach: Reach,
    /// Where each device was last, to be probed directly: some drop broadcasts.
    last_seen: Arc<Mutex<HashMap<String, Ipv4Addr>>>,
}

impl Finder {
    /// Answers probes on a thread of its own, for as long as the app runs.
    pub(super) fn start(
        own: DeviceId,
        reach: Reach,
        port: u16,
        pairing: PairingPort,
    ) -> io::Result<Self> {
        let socket = bind(&reach)?;
        let own = Sought::Device(own.to_string());
        thread::Builder::new()
            .name("discovery".into())
            .spawn(move || answer(&socket, &own, port, &pairing))?;
        Ok(Self {
            reach,
            last_seen: Arc::default(),
        })
    }

    pub(super) fn remember(&self, device: &str, address: IpAddr) {
        if let IpAddr::V4(address) = address {
            let mut last_seen = self
                .last_seen
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            last_seen.insert(device.to_owned(), address);
        }
    }

    /// Where to call the one sought. None when it does not answer.
    pub(super) fn find(&self, sought: &Sought) -> io::Result<Option<SocketAddr>> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
        socket.set_broadcast(self.reach.broadcast)?;
        let probe = serde_json::to_vec(&serde_json::json!({ "orpheus": sought }))?;
        let mut targets = self.targets();
        if let Sought::Device(device) = sought {
            let last_seen = self
                .last_seen
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            targets.extend(last_seen.get(device));
        }
        for _ in 0..ATTEMPTS {
            for target in &targets {
                for port in self.reach.ports.clone() {
                    // An address that cannot be sent to says nothing of the others.
                    if let Err(error) = socket.send_to(&probe, (*target, port)) {
                        log::debug!("probe not sent to {target}: {error}");
                    }
                }
            }
            if let Some(found) = heard(&socket, Instant::now() + WAIT)? {
                if let Sought::Device(device) = sought {
                    self.remember(device, found.ip());
                }
                return Ok(Some(found));
            }
        }
        Ok(None)
    }

    /// This machine, and the broadcast address of each network it is on.
    fn targets(&self) -> Vec<Ipv4Addr> {
        let mut targets = vec![Ipv4Addr::LOCALHOST];
        if !self.reach.broadcast {
            return targets;
        }
        targets.push(Ipv4Addr::BROADCAST);
        match get_if_addrs() {
            Ok(interfaces) => {
                targets.extend(interfaces.into_iter().filter_map(
                    |interface| match interface.addr {
                        IfAddr::V4(address) => address.broadcast,
                        IfAddr::V6(_) => None,
                    },
                ));
            }
            Err(error) => log::warn!("networks not listed: {error}"),
        }
        targets
    }
}

fn bind(reach: &Reach) -> io::Result<UdpSocket> {
    reach
        .ports
        .clone()
        .find_map(|port| UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).ok())
        .ok_or_else(|| io::Error::new(ErrorKind::AddrInUse, "every discovery port is taken"))
}

fn answer(socket: &UdpSocket, own: &Sought, port: u16, pairing: &PairingPort) {
    let mut datagram = [0; DATAGRAM];
    loop {
        // Windows reports here that an earlier answer found nobody: keep listening.
        let Ok((length, from)) = socket.recv_from(&mut datagram) else {
            thread::sleep(Duration::from_millis(100));
            continue;
        };
        let Ok(probe) = serde_json::from_slice::<Probe>(&datagram[..length]) else {
            continue;
        };
        let called = match &probe.orpheus {
            Sought::Pairing => *pairing.lock().unwrap_or_else(PoisonError::into_inner),
            sought @ Sought::Device(_) => (sought == own).then_some(port),
        };
        let Some(orpheus_port) = called else {
            continue;
        };
        let sent = serde_json::to_vec(&Answer { orpheus_port })
            .map_err(io::Error::from)
            .and_then(|answer| socket.send_to(&answer, from));
        if let Err(error) = sent {
            log::debug!("probe not answered: {error}");
        }
    }
}

/// The first answer before the deadline.
fn heard(socket: &UdpSocket, deadline: Instant) -> io::Result<Option<SocketAddr>> {
    let mut datagram = [0; DATAGRAM];
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        socket.set_read_timeout(Some(left))?;
        // A port with nobody on it may answer with an error: the deadline ends the wait.
        let Ok((length, from)) = socket.recv_from(&mut datagram) else {
            continue;
        };
        if let Ok(answer) = serde_json::from_slice::<Answer>(&datagram[..length]) {
            return Ok(Some(SocketAddr::new(from.ip(), answer.orpheus_port)));
        }
    }
}
