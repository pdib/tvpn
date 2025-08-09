# TVPN Architecture Overview

This document describes the technical architecture of TVPN, a custom VPN implementation built in Rust that starts with a simple encrypted UDP tunnel and evolves toward full IKEv2/IPsec support.

## System Overview

TVPN implements a custom VPN solution using a simple encrypted UDP tunnel for learning VPN internals. Unlike traditional VPN software, TVPN is built from scratch to understand how VPN protocols work under the hood.

```
┌─────────────────┐    Internet    ┌─────────────────┐
│   Windows PC    │◄──────────────►│   Linux Server  │
│   (Client)      │  Encrypted UDP │   (VPN Server)  │
│                 │     Tunnel     │                 │
│  ┌───────────┐  │                │  ┌───────────┐  │
│  │ TVPN      │  │                │  │ TVPN      │  │
│  │ Client    │  │                │  │ Server    │  │
│  │ (Rust)    │  │                │  │ (Rust)    │  │
│  └───────────┘  │                │  └───────────┘  │
│  ┌───────────┐  │                │  ┌───────────┐  │
│  │ Packet    │  │                │  │ TUN/TAP   │  │
│  │ Capture   │  │                │  │ Interface │  │
│  └───────────┘  │                │  └───────────┘  │
└─────────────────┘                └─────────────────┘
```

## Core Components

### Client Side (Windows)

#### 1. TVPN Client (`tvpn-client`)
**Language:** Rust  
**Purpose:** Packet capture, encryption, and tunneling

**Responsibilities:**
- Capture outgoing IP packets using WinPcap/Npcap
- Encrypt packets using AES-GCM
- Send encrypted packets to server via UDP
- Receive and decrypt response packets
- Inject decrypted packets back into Windows network stack

**Key Components:**
```rust
// Packet capture
use pcap::Capture;

// Encryption
use aes_gcm::{Aes256Gcm, Key, Nonce};

// UDP transport  
use tokio::net::UdpSocket;

// Packet injection (Windows)
use wintap::Adapter;
```

### Server Side (Linux)

#### 1. TVPN Server (`tvpn-server`)
**Language:** Rust  
**Purpose:** Packet decryption, forwarding, and response routing

**Responsibilities:**
- Listen for encrypted UDP packets from clients
- Decrypt incoming packets using AES-GCM
- Inject packets into Linux network via TUN interface
- Capture response packets from TUN interface
- Encrypt and send responses back to client

**Key Components:**
```rust
// TUN interface
use tun_tap::{Iface, Mode};

// UDP listener
use tokio::net::UdpSocket;

// Packet parsing
use pnet::packet::ip::IpNextHeaderProtocols;
```

## Phase 1: Simple UDP Tunnel Architecture

### Data Flow

```mermaid
sequenceDiagram
    participant A as Windows App
    participant C as TVPN Client
    participant I as Internet
    participant S as TVPN Server
    participant T as Target Server

    A->>C: IP Packet (ping 8.8.8.8)
    C->>C: Encrypt with AES-GCM
    C->>I: UDP packet to server
    I->>S: Encrypted UDP packet
    S->>S: Decrypt packet
    S->>T: Forward ping to 8.8.8.8
    T->>S: Ping response
    S->>S: Encrypt response
    S->>I: UDP packet to client
    I->>C: Encrypted UDP packet
    C->>C: Decrypt packet
    C->>A: Inject ping response
```

### Packet Format

#### Encrypted UDP Payload
```
┌─────────────┬─────────────┬─────────────┬─────────────┐
│   Magic     │   Version   │   Nonce     │ Encrypted   │
│  (4 bytes)  │  (1 byte)   │ (12 bytes)  │   Payload   │
└─────────────┴─────────────┴─────────────┴─────────────┘
```

#### Encrypted Payload (after decryption)
```
┌─────────────┬─────────────────────────────────────────┐
│ Packet Size │         Original IP Packet              │
│  (2 bytes)  │           (variable)                    │
└─────────────┴─────────────────────────────────────────┘
```

## Network Architecture

### IP Address Allocation

```
Internet
│
├── Server Public IP: x.x.x.x/32
│   │
│   └── TUN Interface: 10.8.0.1/24
│       └── Client Virtual IP: 10.8.0.2/32
│
└── Client Public IP: y.y.y.y/32
    │
    └── Captured Traffic: All outgoing packets
```

### Routing Configuration

#### Server Side Routing
```bash
# TUN interface for VPN traffic
ip tuntap add mode tun dev tun0
ip addr add 10.8.0.1/24 dev tun0
ip link set tun0 up

# Route VPN traffic to internet
iptables -t nat -A POSTROUTING -s 10.8.0.0/24 -o eth0 -j MASQUERADE
iptables -A FORWARD -i tun0 -o eth0 -j ACCEPT
iptables -A FORWARD -i eth0 -o tun0 -j ACCEPT
```

#### Client Side Routing
```
No traditional routing - packet capture intercepts traffic before routing
Captured packets are sent through UDP tunnel
Responses are injected back into network stack
```

## Encryption Implementation

### Symmetric Encryption
We use AES-256-GCM for tunnel encryption:

```rust
use aes_gcm::{Aes256Gcm, Key, Nonce, KeyInit};
use aes_gcm::aead::{Aead, OsRng};

// Key derivation (simplified for Phase 1)
let key = Key::<Aes256Gcm>::from_slice(&shared_secret);
let cipher = Aes256Gcm::new(key);

// Encryption
let nonce = Nonce::from_slice(&random_nonce);
let ciphertext = cipher.encrypt(nonce, packet.as_ref())?;
```

### Key Management (Phase 1)
- **Pre-shared key:** Simple shared secret for initial implementation
- **Key rotation:** Not implemented in Phase 1
- **Future:** Replace with proper Diffie-Hellman key exchange

## Component Interfaces

### TVPN Client Interface

```rust
pub struct TvpnClient {
    capture: PacketCapture,
    tunnel: UdpTunnel,
    crypto: AesGcmCrypto,
}

impl TvpnClient {
    pub async fn start(&mut self) -> Result<(), Error>;
    pub async fn capture_packet(&mut self) -> Result<Packet, Error>;
    pub async fn send_encrypted(&mut self, packet: &[u8]) -> Result<(), Error>;
    pub async fn receive_encrypted(&mut self) -> Result<Vec<u8>, Error>;
    pub async fn inject_packet(&mut self, packet: &[u8]) -> Result<(), Error>;
}
```

### TVPN Server Interface

```rust
pub struct TvpnServer {
    listener: UdpSocket,
    tun: TunInterface,
    crypto: AesGcmCrypto,
}

impl TvpnServer {
    pub async fn start(&mut self) -> Result<(), Error>;
    pub async fn receive_encrypted(&mut self) -> Result<(Vec<u8>, SocketAddr), Error>;
    pub async fn forward_packet(&mut self, packet: &[u8]) -> Result<(), Error>;
    pub async fn read_response(&mut self) -> Result<Vec<u8>, Error>;
    pub async fn send_encrypted(&mut self, packet: &[u8], addr: SocketAddr) -> Result<(), Error>;
}
```

## Future Architecture Evolution

### Phase 2: Add Proper Key Exchange
Replace pre-shared key with Diffie-Hellman:
```rust
pub struct KeyExchange {
    // Simplified IKEv2-like exchange
    pub fn negotiate_keys(&mut self) -> Result<SessionKeys, Error>;
}
```

### Phase 3: Add IPsec ESP
Replace simple encryption with proper ESP:
```rust
pub struct EspProcessor {
    pub fn encapsulate(&mut self, packet: &[u8]) -> Result<Vec<u8>, Error>;
    pub fn decapsulate(&mut self, esp_packet: &[u8]) -> Result<Vec<u8>, Error>;
}
```

This architecture provides a foundation for learning VPN internals while maintaining a clear upgrade path to full VPN protocols.

## Security Architecture

### Certificate Hierarchy

```
Root CA (Self-signed)
├── Server Certificate
│   ├── CN: vpn.server
│   ├── Usage: Digital Signature, Key Encipherment
│   └── Extended Usage: Server Authentication
│
└── Client Certificate(s)
    ├── CN: client.name
    ├── Usage: Digital Signature, Key Encipherment
    └── Extended Usage: Client Authentication
```

### Encryption Standards

#### IKE (Internet Key Exchange) v2
- **Encryption:** AES-256-CBC
- **Integrity:** SHA-256
- **DH Group:** Group 14 (2048-bit MODP)
- **PRF:** HMAC-SHA-256

#### ESP (Encapsulating Security Payload)
- **Encryption:** AES-256-CBC or AES-256-GCM
- **Integrity:** SHA-256-HMAC
- **PFS:** Yes (Perfect Forward Secrecy)

### Authentication Flow

```mermaid
sequenceDiagram
    participant C as Client
    participant S as Server
    participant CA as Certificate Authority

    Note over C,CA: Certificate Validation
    C->>S: Present Client Certificate
    S->>CA: Validate Certificate Chain
    CA->>S: Certificate Valid
    S->>C: Accept Connection
    
    Note over C,S: Mutual Authentication
    C->>S: Verify Server Certificate
    S->>C: Provide Server Certificate
    C->>CA: Validate Server Certificate
    CA->>C: Certificate Valid
```

## Component Interfaces

### TVPN Client CLI Interface

```rust
pub enum Command {
    InstallCerts { cert_bundle: PathBuf },
    Configure { server_ip: IpAddr, connection_name: String },
    Connect,
    Disconnect,
    Status,
    ListCerts,
    RemoveCerts,
    Diagnose { output: Option<PathBuf> },
}
```

### TVPN Server Configuration Interface

```rust
pub struct ServerConfig {
    pub server: ServerSettings,
    pub certificates: CertificateSettings,
    pub security: SecuritySettings,
    pub logging: LoggingSettings,
    pub routing: RoutingSettings,
}
```

### strongSwan Integration Interface

The TVPN server integrates with strongSwan through:
- Configuration file generation
- Certificate management
- Status monitoring via `ipsec` commands
- Log parsing and analysis

## Deployment Architecture

### Development Environment
```
Developer Machine (Windows)
├── Rust Development Environment
├── Git Repository
├── Testing Tools
└── Documentation
```

### Server Environment
```
Linux Server (Ubuntu/Debian)
├── strongSwan Installation
├── TVPN Server Binary
├── Certificate Storage
├── Configuration Files
├── Log Files
└── Monitoring Tools
```

### Client Environment
```
Windows Client Machine
├── TVPN Client Tools
├── Certificate Store Integration
├── Windows VPN Configuration
├── PowerShell Scripts
└── Diagnostic Tools
```

## Performance Considerations

### Throughput Optimization
- **Encryption:** Hardware-accelerated AES when available
- **Buffer Sizes:** Optimized for typical internet speeds
- **MTU:** Configured to minimize fragmentation

### Latency Optimization
- **Connection Caching:** Persistent connections
- **Fast Reconnect:** Minimal handshake overhead
- **Route Optimization:** Direct routing when possible

### Resource Usage
- **Memory:** Minimal footprint (~50MB total)
- **CPU:** Low overhead except during connection establishment
- **Network:** Typical overhead 5-10% of base connection

## Monitoring and Observability

### Logging Architecture
```
Application Logs
├── TVPN Server Logs
│   ├── Connection Events
│   ├── Authentication Events
│   ├── Error Events
│   └── Performance Metrics
│
├── strongSwan Logs
│   ├── IKE Negotiations
│   ├── IPsec Events
│   └── Security Events
│
└── System Logs
    ├── Network Events
    ├── Firewall Events
    └── System Resource Usage
```

### Metrics Collection
- Connection count and duration
- Data transfer volumes
- Error rates and types
- Performance metrics (latency, throughput)
- System resource utilization

## Scalability Considerations

### Current Limitations
- Single server design
- Single client per server
- No load balancing
- No high availability

### Future Scalability Options
- Multiple client support
- Server clustering
- Load balancing
- Geographic distribution
- Cloud deployment options

## Security Considerations

### Threat Model
- **Man-in-the-middle attacks:** Mitigated by certificate validation
- **Traffic analysis:** Mitigated by constant tunnel encryption
- **Server compromise:** Limited by certificate-based authentication
- **Client compromise:** Limited by certificate revocation capability

### Security Controls
- **Certificate-based authentication:** No shared secrets
- **Perfect Forward Secrecy:** Session keys not compromised if long-term keys are
- **Certificate revocation:** Ability to revoke compromised certificates
- **Audit logging:** All connection attempts logged

## Technology Stack Summary

| Component | Technology | Purpose |
|-----------|------------|---------|
| Client Application | Rust | Configuration and management |
| Client VPN | Windows Built-in | VPN protocol implementation |
| Server Application | Rust | Server management |
| VPN Server | strongSwan | IPsec/IKEv2 implementation |
| Operating System | Linux (Ubuntu/Debian) | Server platform |
| Certificates | X.509 PKI | Authentication |
| Encryption | AES-256, SHA-256 | Data protection |
| Transport | UDP 500/4500 | Network communication |

This architecture provides a solid foundation for a secure, personal VPN solution while maintaining simplicity and ease of use.
