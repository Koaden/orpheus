//! A link under Noise, keyed by what both devices already share.

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use orpheus_domain::{
    DeviceId, DeviceKind, Event, PeerChannel, Playback, SyncError, SyncKey, SyncMessage,
    VersionVector,
};
use serde::{Deserialize, Serialize};
use snow::{Builder, HandshakeState, TransportState};

use super::broken;
use crate::sqlite::Queued;

const NOISE: &str = "Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s";
/// The longest Noise message, and what of it is left once sealed.
const FRAME: usize = 65_535;
const CHUNK: usize = FRAME - 16;
/// More than any library's log, less than what would exhaust a phone.
const LONGEST: usize = 64 * 1024 * 1024;

/// Said in clear by the caller, for the other to know which key to use.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Calling {
    Sync { device: String },
    Pairing,
}

impl Calling {
    pub(super) fn send(&self, stream: &mut TcpStream) -> Result<(), SyncError> {
        let said = serde_json::to_vec(self).map_err(broken)?;
        write_frame(stream, &said).map_err(broken)
    }

    pub(super) fn receive(stream: &mut TcpStream) -> Result<Self, SyncError> {
        let said = read_frame(stream).map_err(broken)?;
        serde_json::from_slice(&said).map_err(broken)
    }
}

pub struct LanChannel {
    stream: TcpStream,
    noise: TransportState,
}

impl LanChannel {
    /// The handshake of the side that called. Fails unless both hold the same key.
    pub(super) fn initiate(mut stream: TcpStream, key: &SyncKey) -> Result<Self, SyncError> {
        let mut noise = handshake(key)?.build_initiator().map_err(broken)?;
        say(&mut stream, &mut noise)?;
        hear(&mut stream, &mut noise)?;
        Self::after(stream, noise)
    }

    pub(super) fn respond(mut stream: TcpStream, key: &SyncKey) -> Result<Self, SyncError> {
        let mut noise = handshake(key)?.build_responder().map_err(broken)?;
        hear(&mut stream, &mut noise)?;
        say(&mut stream, &mut noise)?;
        Self::after(stream, noise)
    }

    fn after(stream: TcpStream, noise: HandshakeState) -> Result<Self, SyncError> {
        let noise = noise.into_transport_mode().map_err(broken)?;
        Ok(Self { stream, noise })
    }
}

impl PeerChannel for LanChannel {
    fn send(&mut self, message: &SyncMessage) -> Result<(), SyncError> {
        let said = serde_json::to_vec(&Wire::from(message)).map_err(broken)?;
        let length = u32::try_from(said.len()).map_err(broken)?;
        let framed = [&length.to_be_bytes()[..], &said].concat();
        let mut sealed = vec![0; FRAME];
        for chunk in framed.chunks(CHUNK) {
            let size = self
                .noise
                .write_message(chunk, &mut sealed)
                .map_err(broken)?;
            write_frame(&mut self.stream, &sealed[..size]).map_err(broken)?;
        }
        Ok(())
    }

    fn receive(&mut self) -> Result<SyncMessage, SyncError> {
        let mut said = Vec::new();
        let mut opened = vec![0; FRAME];
        loop {
            let sealed = read_frame(&mut self.stream).map_err(broken)?;
            let size = self
                .noise
                .read_message(&sealed, &mut opened)
                .map_err(broken)?;
            said.extend_from_slice(&opened[..size]);
            let Some((length, body)) = said.split_first_chunk::<4>() else {
                continue;
            };
            let length = usize::try_from(u32::from_be_bytes(*length)).map_err(broken)?;
            if length > LONGEST {
                return Err(SyncError::Failed("a message too long".into()));
            }
            if body.len() >= length {
                let wire: Wire = serde_json::from_slice(body).map_err(broken)?;
                return Ok(wire.into());
            }
        }
    }
}

fn handshake(key: &SyncKey) -> Result<Builder<'_>, SyncError> {
    Builder::new(NOISE.parse().map_err(broken)?)
        .psk(0, &key.0)
        .map_err(broken)
}

fn say(stream: &mut TcpStream, noise: &mut HandshakeState) -> Result<(), SyncError> {
    let mut message = vec![0; FRAME];
    let size = noise.write_message(&[], &mut message).map_err(broken)?;
    write_frame(stream, &message[..size]).map_err(broken)
}

/// Whoever hangs up or cannot be understood here holds another key.
fn hear(stream: &mut TcpStream, noise: &mut HandshakeState) -> Result<(), SyncError> {
    let message = read_frame(stream).map_err(|_| SyncError::Refused)?;
    let mut payload = vec![0; FRAME];
    noise
        .read_message(&message, &mut payload)
        .map_err(|_| SyncError::Refused)?;
    Ok(())
}

pub(super) fn write_frame(stream: &mut impl Write, frame: &[u8]) -> io::Result<()> {
    let length = u16::try_from(frame.len()).map_err(io::Error::other)?;
    stream.write_all(&[&length.to_be_bytes()[..], frame].concat())
}

pub(super) fn read_frame(stream: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut length = [0; 2];
    stream.read_exact(&mut length)?;
    let mut frame = vec![0; usize::from(u16::from_be_bytes(length))];
    stream.read_exact(&mut frame)?;
    Ok(frame)
}

/// A `SyncMessage` as it travels.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Wire {
    Hello {
        protocol: u32,
        device: String,
        phone: bool,
        known: Vec<(String, u64)>,
        playback: Option<WirePlayback>,
    },
    Events(Vec<WireEvent>),
    HandOver,
    HandedOver(Option<WirePlayback>),
    Play(WirePlayback),
    Playing,
    Unpair,
}

#[derive(Serialize, Deserialize)]
struct WirePlayback {
    queue: Queued,
    position_ms: u64,
    playing: bool,
}

impl From<&Playback> for WirePlayback {
    fn from(playback: &Playback) -> Self {
        Self {
            queue: Queued::from(&playback.queue),
            position_ms: u64::try_from(playback.position.as_millis()).unwrap_or(u64::MAX),
            playing: playback.playing,
        }
    }
}

impl From<WirePlayback> for Playback {
    fn from(wire: WirePlayback) -> Self {
        Self {
            queue: wire.queue.into(),
            position: Duration::from_millis(wire.position_ms),
            playing: wire.playing,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct WireEvent {
    device: String,
    seq: u64,
    stamp: u64,
    kind: String,
    payload: String,
}

impl From<&SyncMessage> for Wire {
    fn from(message: &SyncMessage) -> Self {
        match message {
            SyncMessage::Hello {
                protocol,
                device,
                kind,
                known,
                playback,
            } => Self::Hello {
                protocol: *protocol,
                device: device.to_string(),
                phone: *kind == DeviceKind::Phone,
                known: known
                    .entries()
                    .map(|(device, seq)| (device.to_string(), seq))
                    .collect(),
                playback: playback.as_ref().map(WirePlayback::from),
            },
            SyncMessage::Events(events) => Self::Events(
                events
                    .iter()
                    .map(|event| WireEvent {
                        device: event.device.to_string(),
                        seq: event.seq,
                        stamp: event.stamp,
                        kind: event.kind.clone(),
                        payload: event.payload.clone(),
                    })
                    .collect(),
            ),
            SyncMessage::HandOver => Self::HandOver,
            SyncMessage::HandedOver(playback) => {
                Self::HandedOver(playback.as_ref().map(WirePlayback::from))
            }
            SyncMessage::Play(playback) => Self::Play(playback.into()),
            SyncMessage::Playing => Self::Playing,
            SyncMessage::Unpair => Self::Unpair,
        }
    }
}

impl From<Wire> for SyncMessage {
    fn from(wire: Wire) -> Self {
        match wire {
            Wire::Hello {
                protocol,
                device,
                phone,
                known,
                playback,
            } => Self::Hello {
                protocol,
                device: DeviceId::new(device),
                kind: if phone {
                    DeviceKind::Phone
                } else {
                    DeviceKind::Computer
                },
                known: known
                    .into_iter()
                    .map(|(device, seq)| (DeviceId::new(device), seq))
                    .collect::<VersionVector>(),
                playback: playback.map(Playback::from),
            },
            Wire::Events(events) => Self::Events(
                events
                    .into_iter()
                    .map(|event| Event {
                        device: DeviceId::new(event.device),
                        seq: event.seq,
                        stamp: event.stamp,
                        kind: event.kind,
                        payload: event.payload,
                    })
                    .collect(),
            ),
            Wire::HandOver => Self::HandOver,
            Wire::HandedOver(playback) => Self::HandedOver(playback.map(Playback::from)),
            Wire::Play(playback) => Self::Play(playback.into()),
            Wire::Playing => Self::Playing,
            Wire::Unpair => Self::Unpair,
        }
    }
}
