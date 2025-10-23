# TVPN Documentation

Welcome to the TVPN (Tiny VPN) documentation. TVPN is a simple educational VPN implementation built in Rust to learn VPN internals.

## What is TVPN?

TVPN is a **learning-focused VPN** that implements a basic encrypted UDP tunnel between Windows and Linux. It captures specific outbound traffic on Windows, encrypts it, sends it through a UDP tunnel to a Linux server, which then forwards it to the internet.

**Important:** This is an educational project, not production-ready software. It demonstrates core VPN concepts without the complexity of full VPN protocols.

## Documentation Structure

### Setup and Installation
- [`installation.md`](installation.md) - Complete installation guide
- [`client-setup.md`](client-setup.md) - Windows client setup (detailed)

### Architecture and Technical Details
- [`architecture.md`](architecture.md) - System architecture overview
- [`protocol.md`](protocol.md) - Packet format and encryption
- [`windows-packet-interception.md`](windows-packet-interception.md) - How WinDivert works

### User Guides
- [`user-guide.md`](user-guide.md) - How to use TVPN
- [`troubleshooting.md`](troubleshooting.md) - Common issues and solutions

## Quick Start

1. **Server**: Deploy to Linux server using `tools/deploy_server/deploy-server.ps1`
2. **Client**: Build on Windows and run as Administrator
3. **Connect**: Traffic matching the filter is automatically tunneled

## Key Features

- ✅ **Simple encrypted UDP tunnel** using AES-256-GCM
- ✅ **Windows client** using WinDivert for packet capture/injection
- ✅ **Linux server** using raw sockets for packet forwarding
- ✅ **Educational focus** - easy to understand code
- ⚠️ **Pre-shared key** authentication (not production-ready)

## Platform Requirements

- **Client:** Windows 10/11 (64-bit) - requires Administrator privileges
- **Server:** Linux (Ubuntu/Debian recommended) - requires root privileges

## Project Status

This is an educational VPN implementation for learning purposes. It demonstrates:
- Packet capture on Windows
- Symmetric encryption
- UDP tunneling
- Packet injection
- Basic VPN routing

**Not suitable for production use.**
