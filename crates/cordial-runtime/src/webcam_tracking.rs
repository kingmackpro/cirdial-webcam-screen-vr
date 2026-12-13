//! Optional localhost receiver for cam-screen-vr's versioned UDP stream.
//!
//! Set CORDIAL_WEBCAM_UDP=127.0.0.1:4242 to enable it. The receiver is
//! non-blocking and only drains packets when the XR frame loop asks for the
//! newest sample. No camera or network listener is opened unless configured.

use std::net::UdpSocket;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::Value;

const PROTOCOL: &str = "webcamvr.tracking";
const VERSION: u64 = 1;
const MAX_AGE: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug)]
pub(super) struct Sample {
    pub sequence: u64,
    pub tracking_ok: bool,
    /// MediaPipe normalized image coordinates, not metres.
    pub head_center: Option<[f32; 3]>,
    received: Instant,
}

impl Sample {
    pub fn is_fresh(self) -> bool {
        self.received.elapsed() <= MAX_AGE
    }
}

struct Receiver {
    socket: UdpSocket,
    latest: Option<Sample>,
}

static RECEIVER: OnceLock<Option<Mutex<Receiver>>> = OnceLock::new();

fn receiver() -> Option<&'static Mutex<Receiver>> {
    RECEIVER
        .get_or_init(|| {
            let address = std::env::var("CORDIAL_WEBCAM_UDP").ok()?;
            let socket = UdpSocket::bind(&address).map_err(|error| {
                eprintln!("[cordial] webcam tracking: cannot bind {address}: {error}");
                error
            }).ok()?;
            socket.set_nonblocking(true).ok()?;
            eprintln!("[cordial] webcam tracking: listening on udp://{address}");
            Some(Mutex::new(Receiver { socket, latest: None }))
        })
        .as_ref()
}

fn number(value: &Value, key: &str) -> Option<f32> {
    let n = value.get(key)?.as_f64()? as f32;
    n.is_finite().then_some(n)
}

fn parse_packet(bytes: &[u8]) -> Option<Sample> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    if value.get("protocol")?.as_str()? != PROTOCOL
        || value.get("version")?.as_u64()? != VERSION
    {
        return None;
    }
    let tracking_ok = value.get("tracking_ok")?.as_bool()?;
    let head = value.get("head");
    let center = head.and_then(|v| v.get("center")).filter(|v| !v.is_null());
    let head_center = center.and_then(|v| {
        Some([number(v, "x")?, number(v, "y")?, number(v, "z")?])
    });
    Some(Sample {
        sequence: value.get("sequence")?.as_u64()?,
        tracking_ok,
        head_center,
        received: Instant::now(),
    })
}

/// Drain queued datagrams and return the newest sample if it is recent.
pub(super) fn latest() -> Option<Sample> {
    let receiver = receiver()?;
    let mut receiver = receiver.lock().unwrap_or_else(|error| error.into_inner());
    let mut buffer = [0u8; 65_507];
    loop {
        match receiver.socket.recv(&mut buffer) {
            Ok(size) => {
                if let Some(sample) = parse_packet(&buffer[..size]) {
                    receiver.latest = Some(sample);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(error) => {
                eprintln!("[cordial] webcam tracking: UDP receive failed: {error}");
                break;
            }
        }
    }
    receiver.latest.filter(|sample| sample.is_fresh())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_v1_packet_and_reads_head_center() {
        let packet = br#"{
            "protocol":"webcamvr.tracking","version":1,"sequence":12,
            "tracking_ok":true,
            "head":{"center":{"x":0.4,"y":0.3,"z":-0.02}}
        }"#;
        let sample = parse_packet(packet).unwrap();
        assert_eq!(sample.sequence, 12);
        assert!(sample.tracking_ok);
        assert_eq!(sample.head_center, Some([0.4, 0.3, -0.02]));
        assert!(sample.is_fresh());
    }

    #[test]
    fn rejects_unknown_protocol_versions_and_malformed_packets() {
        assert!(parse_packet(br#"{"protocol":"other","version":1}"#).is_none());
        assert!(parse_packet(br#"{"protocol":"webcamvr.tracking","version":2}"#).is_none());
        assert!(parse_packet(b"not json").is_none());
    }

    #[test]
    fn accepts_explicit_tracking_loss() {
        let packet = br#"{
            "protocol":"webcamvr.tracking","version":1,"sequence":13,
            "tracking_ok":false,"head":{"center":null}
        }"#;
        let sample = parse_packet(packet).unwrap();
        assert!(!sample.tracking_ok);
        assert_eq!(sample.head_center, None);
    }
}
