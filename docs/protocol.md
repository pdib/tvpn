# TVPN Protocol Specification v1.0

## Overview

TVPN uses a custom UDP-based protocol for tunneling IP packets between a Windows client and Linux server. The protocol is designed for simplicity and learning, focusing on the core concepts of VPN tunneling.

## Transport Layer

- **Protocol**: UDP
- **Default Port**: 51820
- **MTU Considerations**: Maximum packet size 1400 bytes (leaving room for UDP/IP headers)

### MTU (Maximum Transmission Unit) Explained

**MTU** is the largest packet size that can be transmitted over a network link without fragmentation.

#### Why MTU Matters for VPNs:

```
Original Packet Journey (without VPN):
┌─────────────────┐    ┌──────────────┐    ┌─────────────────┐
│   Application   │    │  IP Packet   │    │   Network       │
│     Data        │ →  │ (1500 bytes  │ →  │  (MTU = 1500)   │
│                 │    │   max)       │    │                 │
└─────────────────┘    └──────────────┘    └─────────────────┘

VPN Packet Journey (what we're doing):
┌─────────────────┐    ┌──────────────┐    ┌─────────────────┐    ┌──────────────┐
│   Application   │    │  IP Packet   │    │  TVPN Packet    │    │   Network    │
│     Data        │ →  │ (1500 bytes) │ →  │ (IP + headers   │ →  │ (MTU = 1500) │
│                 │    │              │    │  + encryption)  │    │              │
└─────────────────┘    └──────────────┘    └─────────────────┘    └──────────────┘
```

#### The Problem:
- **Standard Ethernet MTU**: 1500 bytes
- **Our packet overhead**: 
  - IP header: 20 bytes
  - UDP header: 8 bytes  
  - TVPN header: 20 bytes
  - AES-GCM overhead: ~16 bytes (authentication tag)
  - **Total overhead**: ~64 bytes

- **Risk**: If we capture a 1500-byte IP packet and add our 64 bytes of overhead, we get 1564 bytes
- **Problem**: This exceeds the 1500-byte MTU, causing **fragmentation**

#### Why Fragmentation is Bad:
- **Performance**: Fragments sent separately, reassembled at destination
- **Reliability**: If any fragment is lost, entire packet is lost
- **Complexity**: Some networks/firewalls drop fragments

#### Our Solution:
- **Limit TVPN packets to 1400 bytes maximum**
- **Breakdown**:
  - Network MTU: 1500 bytes
  - IP header: -20 bytes  
  - UDP header: -8 bytes
  - Safety margin: -72 bytes
  - **Usable space**: 1400 bytes

#### Packet Size Calculation:
```
Available space for TVPN: 1400 bytes
├─ TVPN header: 20 bytes
├─ AES-GCM tag: 16 bytes  
└─ Original IP packet: 1364 bytes max
```

This ensures our VPN packets never cause fragmentation!

## VPN Tunneling Concept

### What is "Tunneling"?

**Tunneling** is like putting one envelope inside another envelope:

```
Regular Internet Communication:
┌─────────────────┐    ┌──────────────┐    ┌─────────────────┐
│   Your Data     │ →  │  IP Packet   │ →  │   Internet      │
│ "Hello Server"  │    │ src: you     │    │                 │
│                 │    │ dst: server  │    │                 │
└─────────────────┘    └──────────────┘    └─────────────────┘

VPN Tunneling:
┌─────────────────┐    ┌──────────────┐    ┌─────────────────┐    ┌──────────────┐
│   Your Data     │ →  │  IP Packet   │ →  │  TVPN Packet    │ →  │   Internet   │
│ "Hello Server"  │    │ src: you     │    │ src: you        │    │              │
│                 │    │ dst: server  │    │ dst: VPN server │    │              │
└─────────────────┘    └──────────────┘    └─────────────────┘    └──────────────┘
                                          │  ┌──────────────┐  │
                                          │  │ Encrypted:   │  │
                                          │  │ Original IP  │  │
                                          │  │ Packet       │  │
                                          │  └──────────────┘  │
                                          └────────────────────┘
```

### How VPN Tunneling Works

#### Step 1: Packet Capture
```
Your Computer                    VPN Client
┌─────────────────┐            ┌─────────────────┐
│   Web Browser   │ ──────────→│ Packet Capture  │
│ "Get google.com"│            │ Intercepts IP   │
│                 │            │ packet before   │
│                 │            │ it leaves        │
└─────────────────┘            └─────────────────┘
```

#### Step 2: Encryption & Encapsulation
```
Original IP Packet:             TVPN Packet:
┌─────────────────────┐         ┌─────────────────────┐
│ IP Header           │         │ New IP Header       │
│ src: 192.168.1.100  │         │ src: 192.168.1.100  │
│ dst: 172.217.14.110 │   →     │ dst: VPN_SERVER_IP  │
├─────────────────────┤         ├─────────────────────┤
│ TCP Header          │         │ UDP Header          │
├─────────────────────┤         ├─────────────────────┤
│ HTTP Request        │         │ TVPN Header         │
│ "GET / HTTP/1.1"    │         ├─────────────────────┤
│                     │         │ Encrypted:          │
└─────────────────────┘         │ ┌─────────────────┐ │
                                │ │ Original IP     │ │
                                │ │ Packet (entire  │ │
                                │ │ thing above)    │ │
                                │ └─────────────────┘ │
                                └─────────────────────┘
```

#### Step 3: Server Processing
```
VPN Server                      Internet
┌─────────────────┐            ┌─────────────────┐
│ Receive TVPN    │            │                 │
│ packet          │            │                 │
├─────────────────┤            │                 │
│ Decrypt payload │            │                 │
├─────────────────┤            │                 │
│ Extract original│ ──────────→│ Forward to      │
│ IP packet       │            │ 172.217.14.110  │
├─────────────────┤            │ (Google)        │
│ Forward to      │            │                 │
│ internet        │            │                 │
└─────────────────┘            └─────────────────┘
```

### How TVPN Differs from Production VPNs

#### Production VPNs (OpenVPN, WireGuard, etc.)

**System-Level Integration:**
```
┌─────────────────────────────────────────────────────┐
│                Your Computer                        │
│  ┌───────────┐    ┌─────────────┐   ┌─────────────┐ │
│  │    App    │    │    App      │   │    App      │ │
│  └─────┬─────┘    └──────┬──────┘   └──────┬──────┘ │
│        │                 │                 │        │
│        └─────────────────┼─────────────────┘        │
│                          │                          │
│           ┌──────────────▼──────────────┐           │
│           │        OS Network Stack     │           │
│           │                             │           │
│           │  ┌─────────────────────────┐│           │
│           │  │     VPN Interface       ││           │
│           │  │    (tun0/tap0)          ││  ←── ALL traffic
│           │  │                         ││      goes here
│           │  └─────────────────────────┘│           │
│           └─────────────┬───────────────┘           │
│                         │                           │
│                    ┌────▼────┐                      │
│                    │   VPN   │                      │
│                    │ Client  │                      │
│                    └─────────┘                      │
└─────────────────────────────────────────────────────┘
```

**TVPN Phase 1 (Learning Implementation):**
```
┌─────────────────────────────────────────────────────┐
│                Your Computer                        │
│  ┌───────────┐    ┌─────────────┐   ┌─────────────┐ │
│  │    App    │    │    App      │   │    App      │ │
│  └─────┬─────┘    └──────┬──────┘   └──────┬──────┘ │
│        │                 │                 │        │
│        └─────────────────┼─────────────────┘        │
│                          │                          │
│           ┌──────────────▼──────────────┐           │
│           │        OS Network Stack     │           │
│           └─────────────┬───────────────┘           │
│                         │                           │
│                    ┌────▼────┐                      │
│                    │  TVPN   │  ←── Captures SOME   │
│                    │ Client  │      packets using   │
│                    │(Packet  │      Npcap           │
│                    │Capture) │                      │
│                    └─────────┘                      │
└─────────────────────────────────────────────────────┘
```

#### Key Differences:

| Aspect | Production VPN | TVPN Phase 1 |
|--------|----------------|--------------|
| **Traffic Routing** | ALL system traffic | Only captured packets |
| **Integration** | OS network stack | Application-level capture |
| **Transparency** | Completely transparent | Selective capture |
| **Performance** | Optimized kernel code | User-space processing |
| **Complexity** | Full protocol implementation | Learning-focused basics |

#### Why TVPN is Different (and why that's OK):

**Educational Value:**
- **See the packets**: You can observe exactly what's being captured and tunneled
- **Understand encryption**: Watch data get encrypted and decrypted
- **Learn protocols**: Implement the tunneling logic yourself

**Simplicity for Learning:**
- **No kernel drivers**: Easier to debug and understand
- **Packet-by-packet**: See individual packets being processed
- **Incremental**: Build complexity step by step

**Real-World VPN Behavior (Future Phases):**
```
Phase 1: Packet capture + UDP tunnel (Learning)
Phase 2: Add proper key exchange (Security)
Phase 3: System-level routing (Performance)
Phase 4: Full VPN features (Production-ready)
```

### What Happens in TVPN Data Flow:

1. **Windows Client**: "I see a packet going to google.com!"
2. **Capture**: Npcap grabs the packet before it leaves
3. **Encrypt**: AES-GCM encrypts the entire IP packet
4. **Tunnel**: Send encrypted packet to VPN server via UDP
5. **Linux Server**: "Got encrypted packet from client"
6. **Decrypt**: Extract original IP packet
7. **Forward**: Send original packet to google.com via TUN interface
8. **Response**: Google's response comes back to server
9. **Encrypt & Return**: Server encrypts response, sends back to client
10. **Client Inject**: Client decrypts and injects response back into network

This gives you the **learning experience** of implementing VPN concepts without the complexity of production systems!

## Packet Structure

All TVPN packets follow this general structure:

```
UDP Packet (max 1400 bytes)
┌────────────────────────────────────────────────────────────────┐
│                        TVPN Packet                             │
├─────────────────┬──────────────────────────────────────────────┤
│  Packet Header  │              Encrypted Payload               │
│   (20 bytes)    │            (variable length)                 │
└─────────────────┴──────────────────────────────────────────────┘
```

### Packet Header Format (20 bytes)

```
 0                   1                   2                   3
 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
├─┬─┬─┬─┬─┬─┬─┬─┼─┬─┬─┬─┬─┬─┬─┬─┼─┬─┬─┬─┬─┬─┬─┬─┼─┬─┬─┬─┬─┬─┬─┬─┤
│ Version │  Type │         Payload Length        │   Reserved  │
├─┴─┴─┴─┴─┴─┴─┴─┼─┴─┴─┴─┴─┴─┴─┴─┼─┴─┴─┴─┴─┴─┴─┴─┼─┴─┴─┴─┴─┴─┴─┴─┤
│                        Sequence Number                        │
├─┬─┬─┬─┬─┬─┬─┬─┼─┬─┬─┬─┬─┬─┬─┬─┼─┬─┬─┬─┬─┬─┬─┬─┼─┬─┬─┬─┬─┬─┬─┬─┤
│                         Timestamp                             │
│                        (64-bit)                               │
├─┴─┴─┴─┴─┴─┴─┴─┼─┴─┴─┴─┴─┴─┴─┴─┼─┴─┴─┴─┴─┴─┴─┴─┼─┴─┴─┴─┴─┴─┴─┴─┤
│                      (continued)                              │
└─┬─┬─┬─┬─┬─┬─┬─┴─┬─┬─┬─┬─┬─┬─┬─┴─┬─┬─┬─┬─┬─┬─┬─┴─┬─┬─┬─┬─┬─┬─┬─┘
```

#### Header Fields:

- **Version** (4 bits): Protocol version, currently `1`
- **Type** (4 bits): Message type (see Message Types below)
- **Payload Length** (16 bits): Length of encrypted payload in bytes
- **Reserved** (8 bits): Reserved for future use, must be `0`
- **Sequence Number** (32 bits): Packet sequence number for ordering and replay protection
- **Timestamp** (64 bits): Unix timestamp in seconds when packet was created

## Message Types

TVPN defines 5 message types:

```
┌─────┬─────────────────┬─────────────────────────────────────────┐
│Code │      Name       │              Description                │
├─────┼─────────────────┼─────────────────────────────────────────┤
│  1  │ HANDSHAKE       │ Client initiates connection to server   │
│  2  │ HANDSHAKE_RESP  │ Server responds to handshake            │
│  3  │ DATA            │ Encrypted IP packet data                │
│  4  │ KEEPALIVE       │ Keep connection alive (no payload)      │
│  5  │ DISCONNECT      │ Graceful connection termination         │
└─────┴─────────────────┴─────────────────────────────────────────┘
```

## Message Flow

### Connection Establishment

```
Client                                Server
  │                                     │
  │── HANDSHAKE ──────────────────────→ │
  │                                     │ (Validate PSK)
  │                                     │
  │←─────────────── HANDSHAKE_RESP ──── │
  │                                     │
  │── DATA (encrypted IP packets) ────→ │
  │←───────── DATA (encrypted resp) ────│
  │                                     │
```

### Data Transfer

```
Client                                Server
  │                                     │
  │── DATA(IP packet) ────────────────→ │ ──→ Internet
  │                                     │      │
  │                            Internet │←─────┘
  │←─────────────── DATA(response) ──── │
  │                                     │
```

## Handshake Protocol Details

### Authentication Method

TVPN Phase 1 uses **Pre-Shared Key (PSK)** authentication:
- Both client and server share the same secret key
- Key is configured in TOML files (base64 encoded)
- **Important**: PSK must be securely distributed out-of-band

### HANDSHAKE Message (Type 1)

#### Payload Structure (52 bytes)

```
HANDSHAKE Payload:
┌────────────────────────────────────────────────────────────┐
│                       Client ID                            │
│                      (16 bytes)                            │
│                    UUID v4 format                          │
├────────────────────────────────────────────────────────────┤
│  Protocol Ver │   Capabilities   │      Reserved           │
│   (1 byte)    │    (4 bytes)     │     (3 bytes)           │
├────────────────────────────────────────────────────────────┤
│                   Challenge Nonce                          │
│                     (16 bytes)                             │
│                 Random bytes for PSK proof                 │
├────────────────────────────────────────────────────────────┤
│                 PSK Authentication                         │
│                     (16 bytes)                             │
│            HMAC-SHA256(PSK, nonce)[0:16]                   │
└────────────────────────────────────────────────────────────┘
```

#### Field Details:

- **Client ID** (16 bytes): UUID identifying this client session
- **Protocol Version** (1 byte): Must match server version (currently `1`)
- **Capabilities** (4 bytes): Feature flags (all zeros for Phase 1)
- **Reserved** (3 bytes): Must be zero, for future extensions
- **Challenge Nonce** (16 bytes): Random bytes to prevent replay attacks
- **PSK Authentication** (16 bytes): First 16 bytes of HMAC-SHA256(PSK, nonce)

#### PSK Authentication Calculation:

```rust
// Pseudocode for PSK auth
let challenge_nonce = generate_random_16_bytes();
let psk_bytes = base64_decode(preshared_key);
let auth_full = hmac_sha256(psk_bytes, challenge_nonce);
let psk_auth = auth_full[0..16];  // Take first 16 bytes
```

### HANDSHAKE_RESP Message (Type 2)

#### Payload Structure (Variable length: 36-100 bytes)

```
HANDSHAKE_RESP Payload:
┌─────────────────────────────────────────────────────────────┐
│ Status│              Server Response                        │
│(1 byte│                (Variable)                           │
├───────┴─────────────────────────────────────────────────────┤
│                                                             │
│  If Status == 0 (Success):                                  │
│  ┌─────────────────────────────────────────────────────────┐│
│  │                 Assigned VPN IP                         ││
│  │                   (4 or 16 bytes)                       ││
│  │               IPv4 or IPv6 address                      ││
│  ├─────────────────────────────────────────────────────────┤│
│  │              Server Capabilities                        ││
│  │                   (4 bytes)                             ││
│  ├─────────────────────────────────────────────────────────┤│
│  │              Response Authentication                    ││
│  │                   (16 bytes)                            ││
│  │         HMAC-SHA256(PSK, client_nonce + "RESP")         ││
│  └─────────────────────────────────────────────────────────┘│
│                                                             │
│  If Status != 0 (Error):                                    │
│  ┌─────────────────────────────────────────────────────────┐│
│  │                 Error Message                           ││
│  │                (Variable length)                        ││
│  │              UTF-8 string, max 64 bytes                 ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

#### Status Codes:

```
┌──────┬─────────────────┬─────────────────────────────────────┐
│ Code │      Name       │            Description              │
├──────┼─────────────────┼─────────────────────────────────────┤
│  0   │ SUCCESS         │ Handshake accepted                  │
│  1   │ INVALID_PSK     │ Pre-shared key authentication failed│
│  2   │ VERSION_MISMATCH│ Unsupported protocol version        │
│  3   │ SERVER_FULL     │ Server at maximum client capacity   │
│  4   │ MALFORMED       │ Invalid handshake packet format     │
│  5   │ REPLAY_ATTACK   │ Nonce reuse or timestamp too old    │
└──────┴─────────────────┴─────────────────────────────────────┘
```

### Handshake Flow in Detail

#### Step 1: Client Initiation

```
Client generates:
┌─────────────────────────────────────────────────────────────┐
│ client_id = uuid4()                                         │
│ nonce = random_16_bytes()                                   │
│ psk_auth = hmac_sha256(psk, nonce)[0:16]                    │
│                                                             │
│ Sends HANDSHAKE packet with:                                │
│ ├─ client_id                                                │
│ ├─ protocol_version = 1                                     │
│ ├─ capabilities = 0                                         │
│ ├─ nonce                                                    │
│ └─ psk_auth                                                 │
└─────────────────────────────────────────────────────────────┘
```

#### Step 2: Server Validation

```
Server receives HANDSHAKE:
┌─────────────────────────────────────────────────────────────┐
│ 1. Extract nonce from packet                                │
│ 2. Calculate expected_auth = hmac_sha256(psk, nonce)[0:16]  │
│ 3. Compare expected_auth with received psk_auth             │
│ 4. Check protocol version                                   │
│ 5. Check timestamp not too old                              │
│ 6. Store client_id for session tracking                     │
│                                                             │
│ If valid:                                                   │
│ ├─ Assign VPN IP (e.g., 10.8.0.2)                           │
│ ├─ Calculate response_auth = hmac_sha256(psk, nonce+"RESP") │
│ └─ Send SUCCESS response                                    │
│                                                             │
│ If invalid:                                                 │
│ └─ Send appropriate error code                              │
└─────────────────────────────────────────────────────────────┘
```

#### Step 3: Client Verification

```
Client receives HANDSHAKE_RESP:
┌─────────────────────────────────────────────────────────────┐
│ 1. Check status code                                        │
│                                                             │
│ If SUCCESS:                                                 │
│ ├─ Extract assigned VPN IP                                  │
│ ├─ Calculate expected = hmac_sha256(psk, nonce+"RESP")      │
│ ├─ Verify response_auth matches expected                    │
│ ├─ Store VPN IP for session                                 │
│ └─ Connection established!                                  │
│                                                             │
│ If ERROR:                                                   │
│ ├─ Log error message                                        │
│ └─ Connection failed                                        │
└─────────────────────────────────────────────────────────────┘
```

### Security Considerations

#### Replay Attack Prevention:
- **Nonce uniqueness**: Each handshake uses fresh random nonce
- **Timestamp validation**: Server rejects packets older than 60 seconds
- **Session tracking**: Server remembers recent nonces

#### PSK Security:
- **Key length**: 256-bit (32 bytes) minimum
- **Key distribution**: Must be shared securely out-of-band
- **Key rotation**: Should be changed periodically (not automated in Phase 1)

#### Authentication Strength:
- **HMAC-SHA256**: Industry standard, cryptographically secure
- **Truncated MAC**: 16 bytes provides 128-bit security level
- **Bidirectional proof**: Both sides prove knowledge of PSK

### Example Handshake Exchange

```
Client → Server: HANDSHAKE
┌─────────────────────────────────────────────────────────────┐
│ Header: version=1, type=1, payload_len=52, seq=1            │
│ Payload:                                                    │
│   client_id: 550e8400-e29b-41d4-a716-446655440000           │
│   protocol_ver: 1                                           │
│   capabilities: 0x00000000                                  │
│   nonce: 0x1234567890abcdef1234567890abcdef                 │
│   psk_auth: 0xa1b2c3d4e5f6...                               │
└─────────────────────────────────────────────────────────────┘

Server → Client: HANDSHAKE_RESP
┌─────────────────────────────────────────────────────────────┐
│ Header: version=1, type=2, payload_len=25, seq=1            │
│ Payload:                                                    │
│   status: 0 (SUCCESS)                                       │
│   assigned_ip: 10.8.0.2                                     │
│   capabilities: 0x00000000                                  │
│   response_auth: 0xf6e5d4c3b2a1...                          │
└─────────────────────────────────────────────────────────────┘
```

## DATA Message (Type 3)

### Purpose
DATA messages carry the actual tunneled IP packets - this is where the "VPN" magic happens. Each DATA message contains one encrypted IP packet that was captured from the client's network interface.

### Encryption Method
- **Algorithm**: AES-256-GCM (Galois/Counter Mode)
- **Key Derivation**: SHA-256(PSK + "DATA-KEY")  
- **Nonce**: 12 bytes (96 bits) random per packet
- **Authentication**: Built-in with GCM mode (128-bit tag)

### Payload Structure (Variable length)

```
DATA Payload (Encrypted):
┌─────────────────────────────────────────────────────────────┐
│                    GCM Nonce                                │
│                   (12 bytes)                                │
│               Random per packet                             │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│                 Encrypted Data                              │
│               (Variable length)                             │
│                                                             │
│  Contains:                                                  │
│  ┌─────────────────────────────────────────────────────────┐│
│  │              Original IP Packet                         ││
│  │             (Captured packet)                           ││
│  │                                                         ││
│  │  ┌─────────────────────────────────────────────────────┐││
│  │  │ IP Header (20+ bytes)                               │││
│  │  │ src: 192.168.1.100                                  │││
│  │  │ dst: 142.250.185.46 (google.com)                    │││
│  │  ├─────────────────────────────────────────────────────┤││
│  │  │ TCP/UDP/ICMP Header                                 │││
│  │  ├─────────────────────────────────────────────────────┤││
│  │  │ Application Data                                    │││
│  │  │ "GET / HTTP/1.1\r\nHost: google.com..."             │││
│  │  └─────────────────────────────────────────────────────┘││
│  └─────────────────────────────────────────────────────────┘│
├─────────────────────────────────────────────────────────────┤
│                 GCM Authentication Tag                      │
│                     (16 bytes)                              │
│              Proves integrity & authenticity                │
└─────────────────────────────────────────────────────────────┘
```

### Encryption Process

#### Client Side (Outbound):
```
1. Capture IP packet from network interface
   ├─ Original packet: 1480 bytes
   └─ Destination: google.com

2. Generate encryption materials
   ├─ nonce = random_12_bytes()
   ├─ key = sha256(psk + "DATA-KEY")[0:32]
   └─ aad = tvpn_header (for additional auth)

3. Encrypt with AES-GCM
   ├─ Input: original_ip_packet
   ├─ Key: derived_key
   ├─ Nonce: random_nonce
   ├─ AAD: tvpn_header
   └─ Output: ciphertext + auth_tag

4. Create TVPN packet
   ├─ Header: version=1, type=3, payload_len=X, seq=N
   ├─ Nonce: random_nonce (12 bytes)
   ├─ Encrypted data: ciphertext
   └─ Auth tag: auth_tag (16 bytes)

5. Send via UDP to server
```

#### Server Side (Processing):
```
1. Receive TVPN DATA packet
   ├─ Validate header
   └─ Extract nonce, ciphertext, auth_tag

2. Decrypt with AES-GCM
   ├─ Key: sha256(psk + "DATA-KEY")[0:32]
   ├─ Nonce: extracted_nonce
   ├─ AAD: tvpn_header
   ├─ Verify: auth_tag
   └─ Output: original_ip_packet

3. Forward to internet
   ├─ Inject packet into TUN interface
   ├─ Linux routing handles forwarding
   └─ NAT translates source IP

4. Process response (when it arrives)
   ├─ Capture response from TUN interface
   ├─ Encrypt response packet
   ├─ Send back to client
   └─ Client decrypts and injects
```

### Size Calculations

```
Maximum DATA payload calculation:
┌─────────────────────────────────────────────────────────────┐
│ Available TVPN payload space: 1380 bytes                   │
│ ├─ GCM Nonce: 12 bytes                                     │
│ ├─ GCM Auth Tag: 16 bytes                                  │
│ └─ Available for IP packet: 1352 bytes                     │
│                                                             │
│ Therefore:                                                  │
│ ├─ Maximum original IP packet: 1352 bytes                  │
│ ├─ Typical Ethernet packet: 1500 bytes                     │
│ └─ Result: Large packets need fragmentation                 │
└─────────────────────────────────────────────────────────────┘
```

## KEEPALIVE Message (Type 4)

### Purpose
Maintain the VPN connection when no data is being transmitted. Prevents NAT timeouts and detects connection failures.

### Payload Structure
```
KEEPALIVE Payload: EMPTY (0 bytes)
┌─────────────────────────────────────────────────────────────┐
│                    No payload data                          │
│                                                             │
│ The TVPN header is sufficient:                              │
│ ├─ version=1, type=4, payload_len=0                        │
│ ├─ sequence number (for tracking)                           │
│ └─ timestamp (for freshness)                                │
└─────────────────────────────────────────────────────────────┘
```

### Keepalive Behavior

#### Client Behavior:
```
Send KEEPALIVE when:
├─ No DATA packets sent for 30 seconds
├─ No response from server for 60 seconds  
└─ Application idle but connection needed

KEEPALIVE schedule:
├─ Interval: 30 seconds during idle
├─ Timeout: 90 seconds without server response
└─ Action: Reconnect if timeout exceeded
```

#### Server Behavior:
```
Respond to KEEPALIVE:
├─ Receive KEEPALIVE from client
├─ Update client's last-seen timestamp
├─ Send KEEPALIVE response back to client
└─ Reset client timeout timer

Clean up dead connections:
├─ Mark client inactive after 120 seconds
├─ Release assigned VPN IP address
└─ Clean up routing table entries
```

### Example KEEPALIVE Exchange
```
Client → Server: KEEPALIVE
┌─────────────────────────────────────────────────────────────┐
│ Header: version=1, type=4, payload_len=0, seq=42           │
│ Payload: (empty)                                            │
└─────────────────────────────────────────────────────────────┘

Server → Client: KEEPALIVE (response)
┌─────────────────────────────────────────────────────────────┐
│ Header: version=1, type=4, payload_len=0, seq=43           │
│ Payload: (empty)                                            │
└─────────────────────────────────────────────────────────────┘
```

## DISCONNECT Message (Type 5)

### Purpose
Gracefully terminate the VPN connection, allowing both sides to clean up resources properly.

### Payload Structure (Variable: 0-64 bytes)

```
DISCONNECT Payload:
┌─────────────────────────────────────────────────────────────┐
│ Reason Code│                Reason Message                  │
│  (1 byte)  │              (0-63 bytes)                      │
│            │             UTF-8 string                       │
├────────────┴────────────────────────────────────────────────┤
│                                                             │
│ Examples:                                                   │
│ ├─ Code 0: "Normal shutdown"                                │
│ ├─ Code 1: "Network error"                                  │
│ ├─ Code 2: "Authentication expired"                         │
│ └─ Code 3: "Server maintenance"                             │
└─────────────────────────────────────────────────────────────┘
```

### Disconnect Reason Codes

```
┌──────┬─────────────────┬─────────────────────────────────────┐
│ Code │      Name       │            Description              │
├──────┼─────────────────┼─────────────────────────────────────┤
│  0   │ NORMAL          │ User-requested disconnection        │
│  1   │ NETWORK_ERROR   │ Network connectivity issues         │
│  2   │ AUTH_EXPIRED    │ Session authentication expired      │
│  3   │ SERVER_SHUTDOWN │ Server is shutting down             │
│  4   │ CLIENT_ERROR    │ Client-side error occurred          │
│  5   │ PROTOCOL_ERROR  │ Protocol violation detected         │
│  255 │ UNKNOWN         │ Reason not specified                │
└──────┴─────────────────┴─────────────────────────────────────┘
```

### Disconnect Flow

#### Client-Initiated Disconnect:
```
1. User presses Ctrl+C or closes application
   └─ Client decides to disconnect

2. Send DISCONNECT message
   ├─ reason_code = 0 (NORMAL)
   ├─ message = "User requested shutdown"
   └─ Wait up to 5 seconds for server ACK

3. Clean up local resources
   ├─ Stop packet capture
   ├─ Close UDP socket
   ├─ Clear session state
   └─ Exit application

Server response:
├─ Receive DISCONNECT from client
├─ Send DISCONNECT ACK back to client
├─ Release client's VPN IP
├─ Clean up routing entries
└─ Remove from active sessions
```

#### Server-Initiated Disconnect:
```
Scenarios:
├─ Server shutting down for maintenance
├─ Client violated protocol rules
├─ Authentication session expired
└─ Resource exhaustion

Process:
1. Send DISCONNECT to client
   ├─ appropriate reason_code
   └─ descriptive message

2. Wait briefly for client ACK (optional)

3. Clean up server resources
   ├─ Release VPN IP assignment
   ├─ Remove routing entries
   └─ Close session
```

### Example DISCONNECT Exchange

```
Client → Server: DISCONNECT (normal shutdown)
┌─────────────────────────────────────────────────────────────┐
│ Header: version=1, type=5, payload_len=21, seq=99           │
│ Payload:                                                    │
│   reason_code: 0                                            │
│   message: "User requested shutdown"                        │
└─────────────────────────────────────────────────────────────┘

Server → Client: DISCONNECT (acknowledgment)
┌─────────────────────────────────────────────────────────────┐
│ Header: version=1, type=5, payload_len=9, seq=100           │
│ Payload:                                                    │
│   reason_code: 0                                            │
│   message: "Goodbye"                                        │
└─────────────────────────────────────────────────────────────┘
```

---

**Protocol Summary:**

1. **HANDSHAKE/HANDSHAKE_RESP**: Establish secure connection with PSK authentication
2. **DATA**: Tunnel encrypted IP packets bidirectionally  
3. **KEEPALIVE**: Maintain connection during idle periods
4. **DISCONNECT**: Gracefully terminate connection
