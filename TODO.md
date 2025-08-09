# TVPN Development TODO - Learn VPN Internals

**Project:** TVPN (Tiny VPN)  
**Started:** July 13, 2025  
**Status:** Planning Phase  

## Learning Goal

**Objective:** Understand how VPN protocols work by implementing a simple VPN client and server from scratch in Rust.

**What we'll learn:**
- How IKEv2 key exchange works
- How IPsec ESP encryption/decryption works
- How to capture and inject network packets
- How VPN tunneling protocols function
- Network programming and cryptography

## MVP: Custom VPN Implementation

### Phase 1: Basic Tunnel (Week 1-2)
- [ ] **Packet Capture** - Capture outgoing packets on client
- [ ] **UDP Transport** - Send captured packets to server over UDP
- [ ] **Packet Injection** - Inject packets on server side
- [ ] **Basic Routing** - Route packets to internet and back
- [ ] **Simple Encryption** - Encrypt tunnel traffic (AES)

### Phase 2: IKEv2 Implementation (Week 3-4)
- [ ] **IKE_SA_INIT** - Implement initial key exchange
- [ ] **IKE_AUTH** - Implement authentication exchange
- [ ] **Key Derivation** - Derive encryption keys from DH exchange
- [ ] **Certificate Validation** - Validate certificates in auth
- [ ] **SA Management** - Security Association lifecycle

### Phase 3: IPsec ESP (Week 5-6)
- [ ] **ESP Packet Format** - Implement ESP header/trailer
- [ ] **Encryption/Decryption** - AES-CBC or AES-GCM
- [ ] **Authentication** - HMAC for packet integrity
- [ ] **Sequence Numbers** - Anti-replay protection
- [ ] **Fragment Handling** - Handle packet fragmentation

## Post-MVP (Only After MVP Works)
- [ ] Certificate generation automation
- [ ] Better error handling
- [ ] Status checking tools
- [ ] Reconnection logic
- [ ] Kill switch
- [ ] Performance optimization

## MVP Approach

**Philosophy:** Manual first, automate later
- Start with manual commands and scripts
- Only automate what we know works
- Focus on the core VPN functionality first

## Immediate Next Steps

1. **Set up a test VPS** (Ubuntu/Debian recommended)
2. **Install strongSwan manually** following standard guides
3. **Generate certificates with OpenSSL** (standard commands)
4. **Create basic Rust binary** for Windows certificate installation
5. **Test end-to-end connection**

## Out of Scope for MVP

- ❌ Configuration management systems
- ❌ Automatic certificate generation
- ❌ Comprehensive error handling
- ❌ Monitoring and logging
- ❌ Multiple client support
- ❌ Web interfaces
- ❌ Sophisticated testing frameworks
- ❌ Package management
- ❌ Auto-updates

## Success Metrics

✅ **You can connect from Windows to your VPS**  
✅ **Your IP address shows as the VPS IP**  
✅ **Basic web browsing works through the VPN**  

That's it. Everything else comes later.

## Architecture: Custom VPN Protocol Stack

```
┌─────────────────────────────────────────────────┐
│                Application                      │
├─────────────────────────────────────────────────┤
│              TCP/IP Stack                       │
├─────────────────────────────────────────────────┤
│          TVPN Client (Rust)                     │
│  ┌─────────────┐ ┌──────────────┐              │
│  │Packet Capture│ │ IKEv2 Client │              │
│  │   (WinPcap) │ │              │              │
│  └─────────────┘ └──────────────┘              │
│  ┌─────────────┐ ┌──────────────┐              │
│  │ ESP Encrypt │ │ UDP Transport│              │
│  │             │ │              │              │
│  └─────────────┘ └──────────────┘              │
└─────────────────────────────────────────────────┘
                    │
                    │ Encrypted Tunnel
                    ▼
┌─────────────────────────────────────────────────┐
│          TVPN Server (Rust)                     │
│  ┌─────────────┐ ┌──────────────┐              │
│  │IKEv2 Server │ │ UDP Listener │              │
│  │             │ │              │              │
│  └─────────────┘ └──────────────┘              │
│  ┌─────────────┐ ┌──────────────┐              │
│  │ ESP Decrypt │ │Packet Inject │              │
│  │             │ │  (TUN/TAP)   │              │
│  └─────────────┘ └──────────────┘              │
├─────────────────────────────────────────────────┤
│              Linux Network Stack                │
│                 (NAT/Routing)                   │
└─────────────────────────────────────────────────┘
```

## Technical Learning Components

### Network Programming
- **Raw Sockets** - Low-level packet manipulation
- **TUN/TAP Interfaces** - Virtual network interfaces
- **Packet Parsing** - IP, UDP, TCP header parsing
- **Routing Tables** - Understanding network routing

### Cryptography
- **Diffie-Hellman** - Key exchange mathematics
- **AES Encryption** - Symmetric encryption
- **HMAC** - Message authentication
- **PKI** - Public key infrastructure

### Protocol Implementation  
- **State Machines** - IKEv2 negotiation states
- **Binary Protocols** - Packet format parsing
- **Error Handling** - Network error recovery
- **Async Programming** - Handling multiple connections

## Simplified MVP: UDP Tunnel

**Even simpler starting point:**
1. **Client captures packets** going to internet
2. **Encrypt and send** over UDP to server  
3. **Server decrypts** and forwards to internet
4. **Server encrypts response** and sends back
5. **Client decrypts** and injects back to network

**No IKEv2, no IPsec initially** - just a basic encrypted UDP tunnel to learn the concepts.

## Key Rust Crates We'll Need

### Network Programming
- `tun` - TUN/TAP interface creation
- `pnet` - Packet parsing and manipulation  
- `socket2` - Raw socket operations
- `tokio` - Async networking

### Cryptography
- `ring` - Modern crypto primitives
- `x509-parser` - Certificate handling
- `rand` - Cryptographic random numbers

### Windows Integration
- `winapi` or `windows` - Windows APIs
- `wintap` - Windows TAP driver interface

## Chosen Approach: Simple UDP Tunnel (Option A)

**Starting with:** Basic encrypted UDP tunnel to learn packet manipulation
**Later phases:** Add proper IKEv2/IPsec protocols

### Phase 1: UDP Tunnel MVP (Week 1)
- [ ] **Packet Capture (Client)** - Capture outgoing IP packets
- [ ] **Simple Encryption** - AES-GCM encryption for tunnel
- [ ] **UDP Transport** - Send encrypted packets to server
- [ ] **Packet Injection (Server)** - Inject packets into Linux network
- [ ] **Basic Routing** - Forward packets to internet via NAT
- [ ] **Return Path** - Encrypt responses and send back to client

### Success Criteria
✅ Capture a ping packet on Windows  
✅ Encrypt and send to server over UDP  
✅ Server decrypts and forwards ping to internet  
✅ Response comes back through tunnel  
✅ Client receives ping reply

## Documentation Updates Needed

**❌ Current docs assume strongSwan integration - need complete rewrite:**

The documentation in `/docs` was written for the "configure existing tools" approach and mentions strongSwan throughout. Since we're implementing our own VPN protocol, we need to update:

- `docs/architecture.md` - Remove strongSwan, show our custom protocol stack
- `docs/server-setup.md` - Replace strongSwan setup with our server deployment  
- `docs/installation.md` - Remove strongSwan installation steps
- `docs/security.md` - Update to reflect our custom crypto implementation
- `docs/troubleshooting.md` - Remove strongSwan debugging, add our debugging

**✅ Still relevant docs:**
- `docs/user-guide.md` - Basic usage concepts still apply
- `docs/faq.md` - General VPN questions still relevant
- `docs/testing.md` - Testing approaches still useful

## No strongSwan Needed!

**What we're replacing:**
- ❌ strongSwan IKEv2 implementation → ✅ Our Rust IKEv2 implementation
- ❌ strongSwan ESP handling → ✅ Our Rust ESP implementation  
- ❌ strongSwan configuration files → ✅ Our TOML configuration
- ❌ `ipsec` command-line tools → ✅ Our `tvpn-server` tools

**What we still need from the system:**
- ✅ TUN/TAP interfaces (built into Linux/Windows)
- ✅ iptables for NAT (standard Linux networking)
- ✅ Certificates (we'll generate with our tools or OpenSSL)

## So What's the Value of TVPN vs. Just Following a strongSwan Guide?

**Good question!** The value is in the **Windows integration automation**:

### Without TVPN (Manual Process):
1. Follow strongSwan tutorial to set up server
2. Generate certificates with OpenSSL commands
3. Download certificates to Windows
4. Manually import certificates using `certlm.msc`
5. Manually create VPN connection in Windows Settings
6. Manually configure authentication and security settings
7. Manually troubleshoot when it doesn't work

### With TVPN (Automated Process):
1. Run server setup script
2. Run `tvpn-client setup --server-ip YOUR_IP`
3. Click "Connect" in Windows VPN settings

**The Rust code handles the tedious Windows-specific parts:**
- Correct certificate installation to the right Windows stores
- Programmatic VPN profile creation with proper settings
- Validation that everything is configured correctly
- Easy troubleshooting and status checking

## Real MVP Question

**Should we even bother with custom code for MVP?** 

**Option A: Pure Tutorial**
- Write great documentation for manual strongSwan + Windows setup
- No custom code, just detailed instructions
- Fastest to "working VPN"

**Option B: Windows Automation Tools**
- Focus only on automating the Windows certificate and VPN profile setup
- Still manual server setup with scripts
- More useful long-term, still relatively simple

**Which approach interests you more?**
