//! MechBot Crypt: mutually authenticated Noise XX sessions for device links.
//!
//! Trust is established by pinning each device's Noise static public key to a
//! separately provisioned device ID. This module does not provision or store
//! long-term secrets and does not authorize robot motion.

use snow::{params::NoiseParams, Builder, HandshakeState, Keypair, TransportState};

const PROTOCOL: &str = "Noise_XX_25519_ChaChaPoly_BLAKE2s";
const MAX_MESSAGE_LEN: usize = 65_535;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CryptError {
    InvalidProtocol(String),
    InvalidKey(String),
    Handshake(String),
    PeerIdentityMismatch,
    InvalidState,
    MessageTooLarge,
    Transport(String),
}

impl std::fmt::Display for CryptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidProtocol(error) => write!(f, "invalid Noise protocol: {error}"),
            Self::InvalidKey(error) => write!(f, "invalid device key: {error}"),
            Self::Handshake(error) => write!(f, "Noise handshake failed: {error}"),
            Self::PeerIdentityMismatch => write!(f, "peer static key does not match the pinned identity"),
            Self::InvalidState => write!(f, "handshake is not in the required state"),
            Self::MessageTooLarge => write!(f, "message exceeds the Noise transport limit"),
            Self::Transport(error) => write!(f, "Noise transport failed: {error}"),
        }
    }
}

impl std::error::Error for CryptError {}

fn protocol() -> Result<NoiseParams, CryptError> {
    PROTOCOL.parse().map_err(|error: snow::Error| CryptError::InvalidProtocol(error.to_string()))
}

pub struct DeviceIdentity {
    device_id: String,
    keypair: Keypair,
}

impl DeviceIdentity {
    pub fn generate(device_id: impl Into<String>) -> Result<Self, CryptError> {
        let device_id = device_id.into();
        if device_id.trim().is_empty() {
            return Err(CryptError::InvalidKey("device ID must not be empty".into()));
        }
        let keypair = Builder::new(protocol()?)
            .generate_keypair()
            .map_err(|error| CryptError::InvalidKey(error.to_string()))?;
        Ok(Self { device_id, keypair })
    }

    pub fn from_keypair(device_id: impl Into<String>, keypair: Keypair) -> Result<Self, CryptError> {
        let device_id = device_id.into();
        if device_id.trim().is_empty() || keypair.private.is_empty() || keypair.public.is_empty() {
            return Err(CryptError::InvalidKey("device ID and keypair must be non-empty".into()));
        }
        Ok(Self { device_id, keypair })
    }

    pub fn device_id(&self) -> &str { &self.device_id }
    pub fn public_key(&self) -> &[u8] { &self.keypair.public }
}

#[derive(Clone, Copy)]
enum HandshakeRole { Initiator, Responder }

pub struct DeviceHandshake {
    state: Option<HandshakeState>,
    role: HandshakeRole,
    expected_remote_static: Vec<u8>,
}

impl DeviceHandshake {
    pub fn initiate(
        identity: &DeviceIdentity,
        expected_remote_static: &[u8],
    ) -> Result<(Self, Vec<u8>), CryptError> {
        if expected_remote_static.is_empty() {
            return Err(CryptError::InvalidKey("pinned peer key must not be empty".into()));
        }
        let mut state = Builder::new(protocol()?)
            .local_private_key(&identity.keypair.private)
            .build_initiator()
            .map_err(|error| CryptError::Handshake(error.to_string()))?;
        let message = write_handshake(&mut state, &[])?;
        Ok((Self {
            state: Some(state),
            role: HandshakeRole::Initiator,
            expected_remote_static: expected_remote_static.to_vec(),
        }, message))
    }

    pub fn respond(
        identity: &DeviceIdentity,
        expected_remote_static: &[u8],
        message_1: &[u8],
    ) -> Result<(Self, Vec<u8>), CryptError> {
        if expected_remote_static.is_empty() {
            return Err(CryptError::InvalidKey("pinned peer key must not be empty".into()));
        }
        let mut state = Builder::new(protocol()?)
            .local_private_key(&identity.keypair.private)
            .build_responder()
            .map_err(|error| CryptError::Handshake(error.to_string()))?;
        read_handshake(&mut state, message_1)?;
        let message_2 = write_handshake(&mut state, &[])?;
        Ok((Self {
            state: Some(state),
            role: HandshakeRole::Responder,
            expected_remote_static: expected_remote_static.to_vec(),
        }, message_2))
    }

    pub fn finish_initiator(
        mut self,
        message_2: &[u8],
    ) -> Result<(Vec<u8>, DeviceSession), CryptError> {
        if !matches!(self.role, HandshakeRole::Initiator) {
            return Err(CryptError::InvalidState);
        }
        let state = self.state.as_mut().ok_or(CryptError::InvalidState)?;
        read_handshake(state, message_2)?;
        verify_peer(state, &self.expected_remote_static)?;
        let message_3 = write_handshake(state, &[])?;
        let transport = self.state.take().ok_or(CryptError::InvalidState)?
            .into_transport_mode()
            .map_err(|error| CryptError::Handshake(error.to_string()))?;
        Ok((message_3, DeviceSession::new(transport, self.expected_remote_static)))
    }

    pub fn finish_responder(mut self, message_3: &[u8]) -> Result<DeviceSession, CryptError> {
        if !matches!(self.role, HandshakeRole::Responder) {
            return Err(CryptError::InvalidState);
        }
        let state = self.state.as_mut().ok_or(CryptError::InvalidState)?;
        read_handshake(state, message_3)?;
        verify_peer(state, &self.expected_remote_static)?;
        let transport = self.state.take().ok_or(CryptError::InvalidState)?
            .into_transport_mode()
            .map_err(|error| CryptError::Handshake(error.to_string()))?;
        Ok(DeviceSession::new(transport, self.expected_remote_static))
    }
}

fn write_handshake(state: &mut HandshakeState, payload: &[u8]) -> Result<Vec<u8>, CryptError> {
    let mut output = vec![0_u8; MAX_MESSAGE_LEN];
    let length = state.write_message(payload, &mut output)
        .map_err(|error| CryptError::Handshake(error.to_string()))?;
    output.truncate(length);
    Ok(output)
}

fn read_handshake(state: &mut HandshakeState, message: &[u8]) -> Result<Vec<u8>, CryptError> {
    if message.len() > MAX_MESSAGE_LEN { return Err(CryptError::MessageTooLarge); }
    let mut output = vec![0_u8; MAX_MESSAGE_LEN];
    let length = state.read_message(message, &mut output)
        .map_err(|error| CryptError::Handshake(error.to_string()))?;
    output.truncate(length);
    Ok(output)
}

fn verify_peer(state: &HandshakeState, expected: &[u8]) -> Result<(), CryptError> {
    match state.get_remote_static() {
        Some(actual) if actual == expected => Ok(()),
        _ => Err(CryptError::PeerIdentityMismatch),
    }
}

pub struct DeviceSession {
    transport: TransportState,
    peer_static: Vec<u8>,
}

impl DeviceSession {
    fn new(transport: TransportState, peer_static: Vec<u8>) -> Self {
        Self { transport, peer_static }
    }

    pub fn peer_static_key(&self) -> &[u8] { &self.peer_static }

    pub fn seal(&mut self, plaintext: &[u8]) -> Result<Vec<u8>, CryptError> {
        if plaintext.len() > MAX_MESSAGE_LEN - 128 { return Err(CryptError::MessageTooLarge); }
        let mut output = vec![0_u8; plaintext.len() + 128];
        let length = self.transport.write_message(plaintext, &mut output)
            .map_err(|error| CryptError::Transport(error.to_string()))?;
        output.truncate(length);
        Ok(output)
    }

    pub fn open(&mut self, ciphertext: &[u8]) -> Result<Vec<u8>, CryptError> {
        if ciphertext.len() > MAX_MESSAGE_LEN { return Err(CryptError::MessageTooLarge); }
        let mut output = vec![0_u8; ciphertext.len()];
        let length = self.transport.read_message(ciphertext, &mut output)
            .map_err(|error| CryptError::Transport(error.to_string()))?;
        output.truncate(length);
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn establish() -> (DeviceSession, DeviceSession) {
        let master = DeviceIdentity::generate("DK-MASTER").expect("master identity");
        let rover = DeviceIdentity::generate("GAL-01").expect("rover identity");
        let master_pin = rover.public_key().to_vec();
        let rover_pin = master.public_key().to_vec();
        let (initiator, message_1) = DeviceHandshake::initiate(&master, &master_pin).expect("message 1");
        let (responder, message_2) = DeviceHandshake::respond(&rover, &rover_pin, &message_1).expect("message 2");
        let (message_3, master_session) = initiator.finish_initiator(&message_2).expect("initiator finish");
        let rover_session = responder.finish_responder(&message_3).expect("responder finish");
        (master_session, rover_session)
    }

    #[test]
    fn mutually_authenticated_devices_exchange_encrypted_data() {
        let (mut master, mut rover) = establish();
        let frame = master.seal(br#"{"operation":"telemetry.read"}"#).expect("seal");
        assert_ne!(frame, br#"{"operation":"telemetry.read"}"#);
        assert_eq!(rover.open(&frame).expect("open"), br#"{"operation":"telemetry.read"}"#);
        assert!(!master.peer_static_key().is_empty());
        assert!(!rover.peer_static_key().is_empty());
    }

    #[test]
    fn ciphertext_tampering_is_rejected() {
        let (mut master, mut rover) = establish();
        let mut frame = master.seal(b"safe telemetry").expect("seal");
        let last = frame.len() - 1;
        frame[last] ^= 0x80;
        assert!(rover.open(&frame).is_err());
    }

    #[test]
    fn wrong_pinned_identity_is_rejected() {
        let master = DeviceIdentity::generate("DK-MASTER").expect("master");
        let rover = DeviceIdentity::generate("GAL-01").expect("rover");
        let impostor = DeviceIdentity::generate("UNKNOWN").expect("impostor");
        let (initiator, message_1) = DeviceHandshake::initiate(&master, impostor.public_key()).expect("start");
        let (responder, message_2) = DeviceHandshake::respond(&rover, master.public_key(), &message_1).expect("respond");
        assert_eq!(initiator.finish_initiator(&message_2).err(), Some(CryptError::PeerIdentityMismatch));
        drop(responder);
    }

    #[test]
    fn transport_rejects_replayed_or_out_of_order_frames() {
        let (mut master, mut rover) = establish();
        let first = master.seal(b"first").expect("first");
        let second = master.seal(b"second").expect("second");
        assert!(rover.open(&second).is_err());
        assert_eq!(rover.open(&first).expect("first frame"), b"first");
        assert_eq!(rover.open(&second).expect("second frame"), b"second");
        assert!(rover.open(&second).is_err());
    }

    #[test]
    fn empty_peer_pin_is_rejected() {
        let master = DeviceIdentity::generate("DK-MASTER").expect("master");
        assert_eq!(
            DeviceHandshake::initiate(&master, &[]).err().map(|error| error.to_string()),
            Some("invalid device key: pinned peer key must not be empty".into())
        );
    }
}
