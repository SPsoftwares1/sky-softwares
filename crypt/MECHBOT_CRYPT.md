# MechBot Crypt

MechBot Crypt establishes encrypted device-to-device sessions for the MechBot chassis.

## Protocol profile

- Handshake: Noise XX
- Noise suite: Noise_XX_25519_ChaChaPoly_BLAKE2s
- DH: X25519
- Transport encryption and authentication: ChaCha20-Poly1305
- Hash: BLAKE2s, as required by the selected Noise suite

The implementation delegates the cryptographic protocol state machine and primitive operations to the Rust snow Noise implementation. It does not implement a cipher, key exchange, hash, or AEAD primitive itself.

## Current Rust API

The module is available from the existing Crypt binary test target:

- DeviceIdentity::generate creates an ephemeral development identity.
- DeviceHandshake::initiate emits Noise message 1.
- DeviceHandshake::respond consumes message 1 and emits message 2.
- DeviceHandshake::finish_initiator verifies the responder's pinned static key, emits message 3, and returns a transport session.
- DeviceHandshake::finish_responder verifies the initiator's pinned static key and returns a transport session.
- DeviceSession::seal and DeviceSession::open encrypt and authenticate ordered transport frames.

Both endpoints must pin the expected peer static public key from a trusted enrollment process. A device ID is not authenticated merely because it appears in a string; the enrollment registry must bind that ID to the pinned public key.

## Verification

From the repository root:

```sh
cargo test -p crypt mechbot_crypt
cargo test -p crypt
cargo clippy -p crypt --all-targets -- -D warnings
```

Tests cover successful mutual authentication, encrypted round trips, ciphertext tampering, wrong peer pins, out-of-order frames, replay rejection, and empty pins.

## Explicit boundaries

This is a protocol integration prototype, not a production device identity service.

Not implemented here:

- durable key storage, hardware-backed key custody, enrollment, rotation, or revocation;
- a network framing/transport adapter or reconnect/resumption protocol;
- signed firmware and secure boot;
- typed command authorization, command expiry, or safety-rated motion interlocks;
- Zig firmware bindings or ESP32 firmware;
- independent cryptographic review or hardware-in-the-loop validation.

The Noise transport is ordered. A production adapter must serialize writes and reads per session and must establish a fresh session after transport desynchronization. Authentication does not authorize a motion command. MechBot's physical motion remains disabled by default and must remain behind an independent hardware emergency stop and a separate safety controller.
