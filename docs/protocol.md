# TVPN Protocol Specification

Simple UDP tunneling protocol for TVPN.

## Overview

TVPN uses a simple encrypted UDP tunnel to transport IP packets between Windows client and Linux server.

**Transport:** UDP  
**Default Port:** 8080  
**Encryption:** AES-256-GCM  
**Authentication:** Pre-shared key (hardcoded)

## Packet Format

### UDP Payload Structure

```
┌─────────────┬────────────────────────────────────┐
│   Nonce     │     Encrypted IP Packet + Tag      │
│ (12 bytes)  │          (variable length)         │
└─────────────┴────────────────────────────────────┘
```

**Total size:** 12 + len(IP packet) + 16 bytes  
*16 bytes = AES-GCM authentication tag*

### Nonce (12 bytes)

- Random value generated for each packet
- Required for AES-GCM encryption/decryption
- Must be unique per packet (replay protection)
- Transmitted in plaintext (not secret)

### Encrypted Payload

- **Content:** Original IP packet from WinDivert
- **Encryption:** AES-256-GCM
- **Auth tag:** 16 bytes appended by AES-GCM
- **No additional headers:** Just the encrypted IP packet

## Encryption Details

### Algorithm: AES-256-GCM

**Properties:**
- **Key size:** 256 bits (32 bytes)
- **Nonce size:** 96 bits (12 bytes)
- **Tag size:** 128 bits (16 bytes)
- **Authenticated:** Yes (AEAD cipher)

**Rust Implementation:**
```rust
use aes_gcm::{Aes256Gcm, Key, Nonce, KeyInit};
use aes_gcm::aead::Aead;

// Initialize cipher (same on client and server)
let key = Key::<Aes256Gcm>::from_slice(preshared_key_bytes);
let cipher = Aes256Gcm::new(key);

// Encrypt (client side)
let nonce = generate_random_nonce(); // 12 random bytes
let ciphertext = cipher.encrypt(&nonce, ip_packet.as_ref())?;

// Decrypt (server side)
let plaintext = cipher.decrypt(&nonce, ciphertext.as_ref())?;
```

### Key Management

**Current implementation:**
- Pre-shared key hardcoded in source code
- Same key used by client and server
- Key defined in `src/common/crypto.rs`

**Security limitations:**
- No key exchange protocol
- No perfect forward secrecy
- Key compromise affects all past/future traffic

## Packet Flow

### Client to Server (Outbound)

1. **Capture:** WinDivert intercepts IP packet
2. **Encrypt:** AES-256-GCM with random nonce
3. **Package:** Concatenate nonce + ciphertext
4. **Send:** UDP packet to server:8080
5. **Server receives:** UDP payload on port 8080
6. **Decrypt:** Extract nonce, decrypt ciphertext
7. **Inject:** Raw socket injection to real network

### Server to Client (Return)

1. **Capture:** pcap captures return traffic (dst = client IP)
2. **Encrypt:** AES-256-GCM with random nonce
3. **Package:** Concatenate nonce + ciphertext
4. **Send:** UDP packet to client's tunnel address
5. **Client receives:** UDP payload
6. **Decrypt:** Extract nonce, decrypt ciphertext
7. **Inject:** WinDivert injection back into Windows stack

## Message Types

There is only one message type: **Encrypted IP Packet**

No control messages, handshakes, or keepalives. Pure stateless tunneling.

## Connection Establishment

**None!**

TVPN is completely stateless:
- No handshake
- No session establishment
- No connection tracking
- No keepalives

Client simply starts sending encrypted packets, server simply processes them.

## Error Handling

### Decryption Failures

If packet cannot be decrypted:
- Log error
- Drop packet
- Continue processing

**No retransmission** - UDP is best-effort.

### Invalid Packets

If packet is too small, malformed, or invalid:
- Log error
- Drop packet
- Continue processing

## Protocol Limitations

1. **No authentication:** Anyone with the key can connect
2. **No replay protection:** Same nonce = same ciphertext (unlikely with random nonces)
3. **No fragmentation handling:** Large packets may be fragmented by UDP layer
4. **No packet ordering:** UDP provides no ordering guarantees
5. **No connection state:** Completely stateless

## Security Properties

**Provides:**
- Confidentiality (if key is secret)
- Integrity (via AES-GCM auth tag)
- Protection against passive eavesdropping

**Does NOT provide:**
- Forward secrecy
- Identity authentication
- Protection against active attacks
- Key exchange

## Example Packet Traces

### Ping to 8.8.8.8 (Outbound)

```
Original IP packet: 84 bytes
  Version: 4
  Protocol: ICMP (1)
  Src: 192.168.1.100
  Dst: 8.8.8.8
  ICMP Echo Request

Encrypted packet: 100 bytes
  84 (IP packet) + 16 (GCM tag)

UDP payload: 112 bytes
  12 (nonce) + 100 (encrypted)

Total UDP packet: ~140 bytes
  20 (IP header) + 8 (UDP header) + 112 (payload)
```

### Ping Reply (Return)

```
Original IP packet: 84 bytes
  Version: 4
  Protocol: ICMP (1)
  Src: 8.8.8.8
  Dst: 192.168.1.100
  ICMP Echo Reply

[Same encryption process]

UDP payload: 112 bytes
  Sent back to client's source address/port
```

## Comparison to Real VPN Protocols

| Feature | TVPN | OpenVPN | WireGuard | IPsec |
|---------|------|---------|-----------|-------|
| Key Exchange | None (PSK) | TLS | Noise Protocol | IKE |
| Encryption | AES-GCM | AES-GCM | ChaCha20-Poly1305 | AES-GCM |
| Transport | UDP | UDP/TCP | UDP | UDP |
| Handshake | No | Yes | Yes | Yes |
| State | Stateless | Stateful | Stateful | Stateful |
| Auth | PSK | Certificates | Public keys | Certificates/PSK |

## Future Improvements

To make this production-ready, would need:

1. **Key exchange:** Diffie-Hellman or similar
2. **Authentication:** Certificate-based or public key
3. **Handshake:** Establish session before data transfer
4. **Forward secrecy:** Ephemeral keys per session
5. **Replay protection:** Sequence numbers
6. **Fragmentation:** Handle large packets
7. **Keepalives:** Detect dead connections

**But for learning, the current simple protocol is perfect!**
