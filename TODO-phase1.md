# TVPN Phase 1 - Detailed Task Breakdown

**Goal:** Create a basic encrypted UDP tunnel between Windows client and Linux server  
**Timeline:** 1-2 weeks  
**Success:** Capture packets on client → encrypt → send to server → decrypt → forward to internet  

## Prerequisites Setup

### Development Environment
- [x] **Install Rust on Windows**
  - [x] Download and install rustup
  - [x] Verify `cargo --version` works
  - [x] Install additional targets if needed
- [x] **Install Rust on Linux Server**
  - [x] `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
  - [x] Verify installation
- [x] **Install Npcap on Windows**
  - [x] Download Npcap installer
  - [x] Install with WinPcap API compatibility
- [x] **Set up Git repository structure**
  - [x] Create `src/client/` directory
  - [x] Create `src/server/` directory
  - [x] Create `src/common/` directory for shared code
  - [x] Initialize Cargo workspace in root

### Server Environment
- [x] **Prepare Linux server**
  - [x] Ensure public IP access
  - [x] Update system packages
  - [x] Install development tools (`build-essential`, `pkg-config`)
  - [x] Configure firewall for UDP port 51820
- [x] **Test basic connectivity**
  - [x] Verify client can ping server IP
  - [x] Test UDP connectivity with netcat

## Project Structure Setup

### Cargo Workspace Configuration
- [x] **Create root Cargo.toml**
  - [x] Define workspace with client, server, and common crates
  - [x] Set up shared metadata (version, edition)
- [x] **Create client Cargo.toml**
  - [x] Add Windows-specific dependencies (windows, pcap)
  - [x] Add networking dependencies (tokio, socket2)
  - [x] Add CLI dependencies (clap, env_logger)
- [x] **Create server Cargo.toml**
  - [x] Add Linux-specific dependencies (tun, nix)
  - [x] Add networking dependencies (tokio, socket2)
  - [x] Add CLI dependencies (clap, env_logger)
- [x] **Create common Cargo.toml**
  - [x] Add shared protocol dependencies (serde, bincode)
  - [x] Add crypto dependencies (aes-gcm, rand)
  - [x] Add configuration dependencies (toml, anyhow)

### Basic Code Structure
- [ ] **Create common protocol definitions**
  - [ ] Define packet header structure
  - [ ] Define message types (data, handshake, keepalive)
  - [ ] Create serialization/deserialization functions
- [ ] **Create configuration structures**
  - [ ] Client configuration (server IP, port, PSK, interface)
  - [ ] Server configuration (listen port, PSK, routing)
  - [ ] Configuration file parsing and validation

## Client Implementation (Windows)

### Packet Capture Foundation
- [ ] **Research packet capture on Windows**
  - [ ] Study Npcap/WinPcap API documentation
  - [ ] Understand pcap filter syntax
  - [ ] Test basic packet capture with sample code
- [ ] **Implement basic packet capture**
  - [ ] Initialize Npcap library
  - [ ] Enumerate network interfaces
  - [ ] Select appropriate interface (default route)
  - [ ] Open capture handle with promiscuous mode
- [ ] **Implement packet filtering**
  - [ ] Create BPF filter for outbound traffic
  - [ ] Filter by IP protocol (exclude VPN traffic)
  - [ ] Test capture with ping traffic
- [ ] **Packet parsing**
  - [ ] Parse Ethernet frames
  - [ ] Extract IP packets from frames
  - [ ] Validate packet headers
  - [ ] Extract payload data

### Encryption Implementation
- [ ] **Set up cryptographic foundation**
  - [ ] Choose AES-GCM parameters (256-bit key, 96-bit nonce)
  - [ ] Implement key derivation from pre-shared key
  - [ ] Create nonce generation (random + counter)
- [ ] **Implement packet encryption**
  - [ ] Encrypt IP packet payload with AES-GCM
  - [ ] Add authentication tag
  - [ ] Create encrypted packet structure
- [ ] **Implement packet decryption**
  - [ ] Parse encrypted packet structure
  - [ ] Verify authentication tag
  - [ ] Decrypt payload to recover IP packet

### UDP Transport Layer
- [ ] **Implement UDP client**
  - [ ] Create UDP socket for server communication
  - [ ] Handle socket errors and reconnection
  - [ ] Implement basic send/receive
- [ ] **Protocol message handling**
  - [ ] Send encrypted packets to server
  - [ ] Receive encrypted responses from server
  - [ ] Handle protocol errors and malformed packets
- [ ] **Connection management**
  - [ ] Implement handshake with server
  - [ ] Send periodic keepalive messages
  - [ ] Handle connection timeouts

### Packet Injection (Windows)
- [ ] **Research packet injection on Windows**
  - [ ] Study WinDivert or alternative injection methods
  - [ ] Understand Windows networking stack
  - [ ] Test basic packet injection
- [ ] **Implement packet injection**
  - [ ] Initialize injection mechanism
  - [ ] Inject decrypted packets back into network stack
  - [ ] Handle injection errors and validation
- [ ] **Traffic routing integration**
  - [ ] Ensure injected packets are routed correctly
  - [ ] Avoid packet loops (don't capture injected packets)
  - [ ] Test end-to-end packet flow

### Client Configuration and CLI
- [ ] **Configuration file handling**
  - [ ] Create client.toml template
  - [ ] Implement configuration parsing
  - [ ] Add configuration validation
- [ ] **Command-line interface**
  - [ ] Add clap for argument parsing
  - [ ] Implement --config flag
  - [ ] Add --test-config, --test-connection flags
  - [ ] Add status and statistics commands
- [ ] **Error handling and logging**
  - [ ] Set up structured logging
  - [ ] Implement proper error types
  - [ ] Add debug/verbose output modes

## Server Implementation (Linux)

### Network Interface Setup
- [ ] **TUN interface management**
  - [ ] Create TUN interface programmatically
  - [ ] Configure interface IP address
  - [ ] Set interface up/down
  - [ ] Handle interface errors
- [ ] **Routing configuration**
  - [ ] Set up IP forwarding
  - [ ] Configure NAT rules with iptables
  - [ ] Add routes for VPN traffic
  - [ ] Test routing manually first

### UDP Server Foundation
- [ ] **Implement UDP server**
  - [ ] Create UDP socket bound to 51820
  - [ ] Handle multiple client connections
  - [ ] Implement async packet processing with Tokio
- [ ] **Client session management**
  - [ ] Track active client sessions
  - [ ] Associate client IP with session
  - [ ] Handle session timeouts
  - [ ] Implement session cleanup

### Packet Processing Pipeline
- [ ] **Receive encrypted packets**
  - [ ] Parse UDP packets from clients
  - [ ] Validate packet structure
  - [ ] Extract encryption headers
- [ ] **Decrypt and validate**
  - [ ] Decrypt packet payload with AES-GCM
  - [ ] Verify authentication tags
  - [ ] Handle decryption failures
- [ ] **Forward to internet**
  - [ ] Inject decrypted packets into TUN interface
  - [ ] Handle packet routing through Linux stack
  - [ ] Monitor forwarding success/failure

### Return Path Implementation
- [ ] **Monitor outbound traffic**
  - [ ] Capture packets from TUN interface
  - [ ] Parse IP packets for client destinations
  - [ ] Track packet flows and sessions
- [ ] **Encrypt and send responses**
  - [ ] Encrypt response packets with AES-GCM
  - [ ] Send encrypted packets back to client
  - [ ] Handle send failures and retries

### Server Configuration and Management
- [ ] **Configuration file handling**
  - [ ] Create server.toml template
  - [ ] Implement configuration parsing
  - [ ] Add configuration validation
- [ ] **Server daemon mode**
  - [ ] Implement background daemon operation
  - [ ] Add systemd service file
  - [ ] Handle graceful shutdown
- [ ] **Monitoring and statistics**
  - [ ] Track bytes transferred per client
  - [ ] Monitor connection status
  - [ ] Log important events

## Integration and Testing

### Unit Testing
- [ ] **Test packet parsing**
  - [ ] Create test packets with known content
  - [ ] Verify parsing correctness
  - [ ] Test edge cases and malformed packets
- [ ] **Test encryption/decryption**
  - [ ] Verify encrypt/decrypt round-trip
  - [ ] Test with different packet sizes
  - [ ] Verify authentication tag validation
- [ ] **Test configuration parsing**
  - [ ] Test valid configuration files
  - [ ] Test invalid configuration files
  - [ ] Verify error messages

### Integration Testing
- [ ] **Test client-server communication**
  - [ ] Set up test server and client
  - [ ] Verify handshake process
  - [ ] Test basic packet transmission
- [ ] **Test end-to-end packet flow**
  - [ ] Generate test traffic (ping)
  - [ ] Verify packet capture on client
  - [ ] Verify packet decryption on server
  - [ ] Verify response path works
- [ ] **Test error conditions**
  - [ ] Test with wrong pre-shared key
  - [ ] Test with network disconnection
  - [ ] Test with malformed packets

### Real-world Testing
- [ ] **Test with actual internet traffic**
  - [ ] Test HTTP requests through tunnel
  - [ ] Verify IP address change
  - [ ] Test DNS resolution
- [ ] **Performance testing**
  - [ ] Measure latency overhead
  - [ ] Test throughput with large transfers
  - [ ] Monitor CPU and memory usage
- [ ] **Reliability testing**
  - [ ] Test long-running connections
  - [ ] Test connection recovery
  - [ ] Test with different network conditions

## Documentation and Polish

### Technical Documentation
- [ ] **Code documentation**
  - [ ] Add rustdoc comments to all public functions
  - [ ] Document protocol packet formats
  - [ ] Create architecture diagrams
- [ ] **Setup instructions**
  - [ ] Write step-by-step build instructions
  - [ ] Document configuration options
  - [ ] Create troubleshooting guide

### User Experience
- [ ] **Error messages**
  - [ ] Make error messages user-friendly
  - [ ] Add helpful suggestions for common issues
  - [ ] Implement proper exit codes
- [ ] **Status and monitoring**
  - [ ] Add connection status display
  - [ ] Show throughput statistics
  - [ ] Display connection quality metrics

## Success Criteria Validation

### Functional Tests
- [ ] **Basic connectivity**
  - [ ] Client can connect to server
  - [ ] Authentication works with correct PSK
  - [ ] Authentication fails with wrong PSK
- [ ] **Traffic tunneling**
  - [ ] HTTP request works through tunnel
  - [ ] Response is received correctly
  - [ ] IP address shows as server IP
- [ ] **Reliability**
  - [ ] Connection survives network interruption
  - [ ] No packet loss under normal conditions
  - [ ] Graceful handling of errors

### Performance Benchmarks
- [ ] **Latency**
  - [ ] Ping latency increase < 50ms
  - [ ] HTTP request latency reasonable
- [ ] **Throughput**
  - [ ] Can handle sustained traffic
  - [ ] No memory leaks during operation
- [ ] **Resource usage**
  - [ ] Client CPU usage < 10% under normal load
  - [ ] Server CPU usage < 20% under normal load

## Security Validation

### Encryption Testing
- [ ] **Verify encryption**
  - [ ] Captured tunnel traffic is encrypted
  - [ ] No plaintext data visible in packet dumps
  - [ ] Different packets have different ciphertext
- [ ] **Key management**
  - [ ] PSK is not logged or exposed
  - [ ] Nonces are not reused
  - [ ] Authentication tags are verified

### Attack Resistance
- [ ] **Basic attack tests**
  - [ ] Replay attacks are detected
  - [ ] Modified packets are rejected
  - [ ] Wrong authentication fails

## Phase 1 Completion Checklist

### Core Functionality
- [ ] Client captures outbound IP packets
- [ ] Client encrypts packets with AES-GCM
- [ ] Client sends encrypted packets to server via UDP
- [ ] Server receives and decrypts packets
- [ ] Server forwards packets to internet via TUN interface
- [ ] Server captures response packets
- [ ] Server encrypts and sends responses back to client
- [ ] Client decrypts and injects response packets

### Configuration and Usability
- [ ] Configuration files work correctly
- [ ] Client and server can be started with simple commands
- [ ] Basic status and error reporting works
- [ ] Simple troubleshooting tools available

### Testing and Validation
- [ ] End-to-end testing passes
- [ ] Can browse web through tunnel
- [ ] IP address shows as server IP
- [ ] No major security vulnerabilities

### Documentation
- [ ] Build and setup instructions complete
- [ ] Basic usage documentation available
- [ ] Known limitations clearly documented

## Next Phase Planning

### Phase 2 Preparation
- [ ] Document lessons learned from Phase 1
- [ ] Identify performance bottlenecks
- [ ] Plan proper key exchange implementation
- [ ] Research IKEv2 protocol details

### Technical Debt
- [ ] List shortcuts taken in Phase 1
- [ ] Plan proper error handling improvements
- [ ] Identify code refactoring needs
- [ ] Plan testing framework improvements

---

**Note:** This breakdown assumes a learning-focused approach where understanding the implementation is more important than production-ready code. Each task should be approached with curiosity about how VPNs work internally.
