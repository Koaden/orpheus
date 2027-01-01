//! The devices around on the local network: found by a UDP probe, spoken to over TCP
//! under Noise. No server, and nothing leaves the network.

use std::io;
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::ops::RangeInclusive;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use orpheus_domain::{DeviceId, PairedDevice, PairingCode, PeerNetwork, SyncError, SyncKey};
use spake2::{Ed25519Group, Identity, Password, Spake2};

pub use channel::LanChannel;
use channel::{Calling, read_frame, write_frame};
use discovery::{Finder, PairingPort, Sought};

mod channel;
mod discovery;

/// How long a silent device is waited for.
const PATIENCE: Duration = Duration::from_secs(30);
/// How long a caller has to prove it is paired, however slowly it speaks.
const HANDSHAKE: Duration = Duration::from_secs(10);
/// How long a code can be typed on the other device.
const PAIRING_WINDOW: Duration = Duration::from_secs(120);

/// Where devices are looked for.
#[derive(Debug, Clone)]
pub struct Reach {
    /// A device listens on the first of these that is free.
    pub ports: RangeInclusive<u16>,
    /// Whether to look beyond this machine.
    pub broadcast: bool,
}

impl Reach {
    pub fn local_network() -> Self {
        Self {
            ports: 47613..=47617,
            broadcast: true,
        }
    }
}

#[derive(Clone)]
pub struct LanPeerNetwork {
    listener: Arc<TcpListener>,
    finder: Finder,
    pairing: PairingPort,
}

impl LanPeerNetwork {
    /// Starts answering to those looking for this device.
    pub fn start(own: &DeviceId, reach: Reach) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))?;
        let pairing = Arc::new(Mutex::new(None));
        let finder = Finder::start(
            own.clone(),
            reach,
            listener.local_addr()?.port(),
            Arc::clone(&pairing),
        )?;
        Ok(Self {
            listener: Arc::new(listener),
            finder,
            pairing,
        })
    }

    fn open_pairing(&self, port: u16) {
        *self.pairing.lock().unwrap_or_else(PoisonError::into_inner) = Some(port);
    }

    fn pairing_call(&self) -> Result<TcpStream, SyncError> {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(broken)?;
        listener.set_nonblocking(true).map_err(broken)?;
        let port = listener.local_addr().map_err(broken)?.port();
        self.open_pairing(port);
        let closes = Instant::now() + PAIRING_WINDOW;
        let call = loop {
            match listener.accept() {
                Ok((stream, _)) => break Ok(stream),
                Err(error) if error.kind() != io::ErrorKind::WouldBlock => {
                    break Err(broken(error));
                }
                Err(_) if Instant::now() > closes || !self.is_open(port) => {
                    break Err(SyncError::Unreachable);
                }
                Err(_) => thread::sleep(Duration::from_millis(100)),
            }
        };
        self.close_pairing(port);
        call
    }

    fn is_open(&self, port: u16) -> bool {
        *self.pairing.lock().unwrap_or_else(PoisonError::into_inner) == Some(port)
    }

    /// A code shown since has opened another window, which stays open.
    fn close_pairing(&self, port: u16) {
        let mut open = self.pairing.lock().unwrap_or_else(PoisonError::into_inner);
        if *open == Some(port) {
            *open = None;
        }
    }
}

impl PeerNetwork for LanPeerNetwork {
    type Channel = LanChannel;
    type Incoming = (TcpStream, SocketAddr);

    fn connect(
        &self,
        own: &DeviceId,
        peer: &PairedDevice,
    ) -> Result<Option<LanChannel>, SyncError> {
        let sought = Sought::Device(peer.id.to_string());
        let Some(address) = self.finder.find(&sought).map_err(broken)? else {
            return Ok(None);
        };
        let mut stream = dial(address)?;
        let calling = Calling::Sync {
            device: own.to_string(),
        };
        calling.send(&mut stream)?;
        LanChannel::initiate(stream, &peer.key).map(Some)
    }

    fn wait_for_call(&self) -> Result<Self::Incoming, SyncError> {
        self.listener.accept().map_err(broken)
    }

    fn accept(
        &self,
        (mut stream, from): Self::Incoming,
        key_of: &dyn Fn(&DeviceId) -> Option<SyncKey>,
    ) -> Result<(DeviceId, LanChannel), SyncError> {
        patient(&stream)?;
        let _deadline = hang_up_after(&stream, HANDSHAKE)?;
        let Calling::Sync { device } = Calling::receive(&mut stream)? else {
            return Err(SyncError::Refused);
        };
        let device = DeviceId::new(device);
        let key = key_of(&device).ok_or(SyncError::Refused)?;
        let channel = LanChannel::respond(stream, &key)?;
        self.finder.remember(&device.to_string(), from.ip());
        Ok((device, channel))
    }

    fn offer_pairing(&self, code: &PairingCode) -> Result<(LanChannel, SyncKey), SyncError> {
        let mut stream = self.pairing_call()?;
        stream.set_nonblocking(false).map_err(broken)?;
        patient(&stream)?;
        let Calling::Pairing = Calling::receive(&mut stream)? else {
            return Err(SyncError::Refused);
        };
        let key = agree(&mut stream, code)?;
        let channel = LanChannel::respond(stream, &key)?;
        Ok((channel, key))
    }

    fn cancel_pairing(&self) {
        *self.pairing.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    fn join_pairing(&self, code: &PairingCode) -> Result<(LanChannel, SyncKey), SyncError> {
        // A window of its own would answer the search first.
        self.cancel_pairing();
        let found = self.finder.find(&Sought::Pairing).map_err(broken)?;
        let mut stream = dial(found.ok_or(SyncError::Unreachable)?)?;
        Calling::Pairing.send(&mut stream)?;
        let key = agree(&mut stream, code)?;
        let channel = LanChannel::initiate(stream, &key)?;
        Ok((channel, key))
    }
}

/// Turns the short code both know into a strong key, without letting who listens try
/// codes against what was said.
fn agree(stream: &mut TcpStream, code: &PairingCode) -> Result<SyncKey, SyncError> {
    let (exchange, ours) = Spake2::<Ed25519Group>::start_symmetric(
        &Password::new(code.as_str()),
        &Identity::new(b"orpheus pairing"),
    );
    write_frame(stream, &ours).map_err(broken)?;
    let theirs = read_frame(stream).map_err(|_| SyncError::Refused)?;
    let agreed = exchange.finish(&theirs).map_err(|_| SyncError::Refused)?;
    let key = agreed.try_into().map_err(|_| SyncError::Refused)?;
    Ok(SyncKey(key))
}

fn dial(address: SocketAddr) -> Result<TcpStream, SyncError> {
    let stream = TcpStream::connect_timeout(&address, Duration::from_secs(5))
        .map_err(|_| SyncError::Unreachable)?;
    patient(&stream)?;
    Ok(stream)
}

/// Cuts the connection once the time is up, unless what is returned was dropped.
fn hang_up_after(stream: &TcpStream, time: Duration) -> Result<mpsc::Sender<()>, SyncError> {
    let watched = stream.try_clone().map_err(broken)?;
    let (done, waiting) = mpsc::channel();
    thread::spawn(move || {
        if waiting.recv_timeout(time) == Err(RecvTimeoutError::Timeout) {
            // It may be gone already, which is as good.
            let _gone = watched.shutdown(Shutdown::Both);
        }
    });
    Ok(done)
}

fn patient(stream: &TcpStream) -> Result<(), SyncError> {
    stream.set_read_timeout(Some(PATIENCE)).map_err(broken)?;
    stream.set_write_timeout(Some(PATIENCE)).map_err(broken)
}

fn broken(error: impl std::fmt::Display) -> SyncError {
    SyncError::Failed(error.to_string())
}
