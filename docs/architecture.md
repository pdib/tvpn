# TVPN Architecture Overview

This document describes the technical architecture of TVPN, a simple educational VPN implementation built in Rust.

## System Overview

TVPN implements a basic encrypted UDP tunnel for learning VPN internals. It captures specific outbound traffic on Windows, encrypts it, and forwards it through a Linux server to the internet.

```
┌──────────────────┐    Internet    ┌──────────────────┐
│   Windows PC     │◄──────────────►│   Linux Server   │
│   (Client)       │  Encrypted UDP │   (VPN Server)   │
│                  │     Tunnel     │                  │
│  ┌────────────┐  │                │  ┌────────────┐  │
│  │ TVPN       │  │                │  │ TVPN       │  │
│  │ Client     │  │                │  │ Server     │  │
│  │ (Rust)     │  │                │  │ (Rust)     │  │
│  └────────────┘  │                │  └────────────┘  │
│  ┌────────────┐  │                │  ┌────────────┐  │
│  │ WinDivert  │  │                │  │ Raw Socket │  │
│  │ Capture    │  │                │  │ Injection  │  │
│  └────────────┘  │                │  └────────────┘  │
└──────────────────┘                └──────────────────┘
```

## Core Components

### Client Side (Windows Only)

#### TVPN Client (`tvpn-client`)
**Language:** Rust  
**Platform:** Windows 10/11 (64-bit)  
**Privileges Required:** Administrator  

**Key Responsibilities:**
- Check for administrative privileges (exits if not admin)
- Capture outbound IP packets using WinDivert
- Encrypt packets using AES-256-GCM
- Send encrypted packets to server via UDP
- Receive and decrypt response packets
- Inject decrypted packets back into Windows network stack

**Key Dependencies:**
```toml
windivert = "0.5"       # Packet capture and injection
aes-gcm = "0.10"        # AES-256-GCM encryption
```

**WinDivert Filter:**
Currently captures:
```rust
"outbound && !loopback && (ip && (ip.DstAddr == 8.8.8.8 || ip.DstAddr == 34.117.59.81))"
```

### Server Side (Linux Only)

#### TVPN Server (`tvpn-server`)
**Language:** Rust  
**Platform:** Linux (Ubuntu/Debian recommended)  
**Privileges Required:** Root

**Key Responsibilities:**
- Listen for encrypted UDP packets from clients
- Decrypt incoming packets using AES-256-GCM
- Inject packets into network via raw sockets
- Capture return traffic using pcap
- Encrypt and send responses back to client

**Key Dependencies:**
```toml
libc = "0.2"      # Raw socket operations
pcap = "2.0"      # Return traffic capture
aes-gcm = "0.10"  # AES-256-GCM encryption
```

## Data Flow

```
┌─────────────┐
│ Windows App │
│ (ping 8.8.8.8)
└──────┬──────┘
       │
       ▼
┌─────────────────┐
│  WinDivert      │  Intercepts packet
│  Filter         │  (outbound to 8.8.8.8)
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  TVPN Client    │  Encrypts packet
│  AES-256-GCM    │  (nonce + ciphertext)
└──────┬──────────┘
       │
       │ UDP tunnel
       ▼
┌─────────────────┐
│  TVPN Server    │  Decrypts packet
│  AES-256-GCM    │  (recovers IP packet)
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  Raw Socket     │  Injects packet
│  Injection      │  (to real network)
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  8.8.8.8        │  Receives ping
│  (Google DNS)   │  Sends response
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  pcap Capture   │  Captures return
│  (server side)  │  (dst: client IP)
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  TVPN Server    │  Encrypts response
│  AES-256-GCM    │  
└──────┬──────────┘
       │
       │ UDP tunnel
       ▼
┌─────────────────┐
│  TVPN Client    │  Decrypts response
│  AES-256-GCM    │  
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  WinDivert      │  Injects packet
│  Injection      │  (into Windows stack)
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  Windows App    │  Receives ping reply
└─────────────────┘
```

## Packet Format

### UDP Tunnel Packet

```
┌─────────────┬─────────────────────────────────┐
│   Nonce     │      Encrypted Payload          │
│ (12 bytes)  │  (IP packet + 16-byte auth tag) │
└─────────────┴─────────────────────────────────┘
```

**Nonce (12 bytes):**
- Random value for AES-GCM
- Must be unique for each packet
- Used for encryption and decryption

**Encrypted Payload:**
- Original IP packet (encrypted)
- AES-GCM authentication tag (16 bytes)
- Total size varies based on original packet

**Example sizes:**
- ICMP ping (84 bytes IP packet):
  - Nonce: 12 bytes
  - Encrypted IP + tag: 100 bytes
  - Total UDP payload: 112 bytes

## Encryption Implementation

### AES-256-GCM

```rust
use aes_gcm::{Aes256Gcm, Key, Nonce, KeyInit};
use aes_gcm::aead::Aead;

// Initialization (same on client and server)
let key = Key::<Aes256Gcm>::from_slice(preshared_key);
let cipher = Aes256Gcm::new(key);

// Encryption (client)
let nonce = Nonce::from_slice(&random_nonce);
let ciphertext = cipher.encrypt(nonce, ip_packet)?;

// Decryption (server)
let plaintext = cipher.decrypt(nonce, ciphertext)?;
```

### Key Management

**Current Implementation:**
- Pre-shared key (hardcoded in source)
- Same key on client and server
- No key rotation
- No key exchange protocol

**Security Note:**  
This is **not production-ready**. Pre-shared keys are acceptable for learning but not for real-world use.

## Network Configuration

### Server Side

**IP Forwarding:**
```bash
sysctl -w net.ipv4.ip_forward=1
```

**NAT Configuration:**
Linux connection tracking automatically handles NAT when injecting packets with the client's source IP.

**Firewall:**
```bash
# Allow UDP on listening port (default 8080)
ufw allow 8080/udp
```

### Client Side

**No routing changes required**  
WinDivert intercepts packets before routing, so no route table modifications needed.

**Packet Flow:**
1. Application sends packet
2. WinDivert intercepts (before routing)
3. Packet sent through UDP tunnel
4. Response injected back into network stack

## Component Interfaces

### Client Interface

```rust
pub struct PacketForwarder;

impl PacketForwarder {
    pub fn new() -> Result<Self>;
    pub fn forward_packet(&self, ip_packet: &[u8], wdv: &WinDivert) -> Result<()>;
}

pub struct UdpTunnel {
    socket: UdpSocket,
    server_addr: SocketAddr,
}

impl UdpTunnel {
    pub fn new(server_addr: &str) -> Result<Self>;
    pub fn send_packet(&self, nonce: &[u8], data: &[u8]) -> Result<()>;
    pub fn receive_packet(&self) -> Result<Vec<u8>>;
}
```

### Server Interface

```rust
pub struct PacketForwarder {
    client_routes: Arc<Mutex<HashMap<Ipv4Addr, SocketAddr>>>,
}

impl PacketForwarder {
    pub fn new() -> Result<Self>;
    pub fn register_client(&self, client_ip: Ipv4Addr, tunnel_addr: SocketAddr);
    pub fn forward_packet(&self, ip_packet: &[u8], tunnel_addr: SocketAddr, interface_ip: &Ipv4Addr) -> Result<()>;
}

pub struct ReturnTrafficCapture {
    capture: Option<Capture<Active>>,
    client_routes: Arc<Mutex<HashMap<Ipv4Addr, SocketAddr>>>,
}
```

## Security Considerations

### Current Limitations

1. **Pre-shared key** - Not secure for real-world use
2. **No authentication** - Any client with the key can connect
3. **No key rotation** - Compromise is permanent
4. **Limited traffic filtering** - Only specific destinations captured
5. **No user isolation** - Single-user design

### Threat Model

**Protected against:**
- Passive eavesdropping on network
- Basic traffic analysis

**NOT protected against:**
- Active man-in-the-middle attacks
- Server compromise
- Client compromise
- Key compromise (no forward secrecy)

### Best Practices

- Use only on trusted networks
- Change pre-shared key from default
- Monitor server logs
- Don't use for sensitive traffic
- Consider this educational only

## Performance Characteristics

### Throughput
- **Encryption overhead:** ~5-10% CPU
- **UDP overhead:** Minimal
- **Network overhead:** ~28 bytes per packet (nonce + auth tag + UDP headers)

### Latency
- **Encryption/decryption:** < 1ms
- **Network latency:** Depends on client-server distance
- **Total overhead:** Typically < 5ms on local network

### Resource Usage
- **Client memory:** ~10-20 MB
- **Server memory:** ~20-30 MB
- **CPU:** Low (< 5% on modern hardware)

## Deployment Architecture

```
Development:
├── Windows Development Machine
│   ├── Rust toolchain
│   ├── WinDivert SDK
│   └── Git repository
│
└── Linux Server (VPS/Cloud)
    ├── Rust toolchain (for building)
    ├── Systemd service
    └── Firewall configuration
```

## Technology Stack

| Component | Technology | Purpose |
|-----------|------------|---------|
| Client Language | Rust | Performance and safety |
| Server Language | Rust | Performance and safety |
| Packet Capture (Windows) | WinDivert | Kernel-level packet capture/injection |
| Packet Capture (Linux) | pcap | Return traffic capture |
| Packet Injection (Linux) | Raw sockets | Kernel-level packet injection |
| Encryption | AES-256-GCM | Authenticated encryption |
| Transport | UDP | Low-latency transport |
| Platform (Client) | Windows 10/11 | Target platform |
| Platform (Server) | Linux | Target platform |

## Future Enhancements

### Possible Improvements

1. **Proper key exchange** - Implement Diffie-Hellman
2. **Certificate authentication** - Replace pre-shared key
3. **Traffic filtering UI** - Configure which traffic to tunnel
4. **Multi-client support** - Support multiple simultaneous clients
5. **Better logging** - Structured logging and metrics
6. **Configuration file** - External configuration instead of hardcoded values

### Not Planned

- IKEv2/IPsec (use strongSwan instead)
- GUI application (CLI only)
- Mobile clients (Windows only)
- Commercial use (educational only)

This architecture provides a foundation for learning VPN internals without the complexity of production VPN software.
