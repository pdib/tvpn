# TVPN Installation Guide

Complete installation guide for TVPN - a simple educational VPN implementation.

## Overview

TVPN consists of:
- **Client:** Windows application (requires Administrator)
- **Server:** Linux application (requires root)
- **Deployment:** PowerShell script for server deployment

## Prerequisites

### Server Requirements
- Linux VPS/VM (Ubuntu 20.04+ or Debian 11+recommended)
- Minimum 512 MB RAM, 5 GB disk
- Root SSH access
- Public IP address

### Client Requirements
- Windows 10 or 11 (64-bit)
- Administrator privileges
- Rust toolchain installed
- Git (for cloning repository)

## Installation Steps

### Step 1: Build TVPN Locally

1. **Install Rust** (if not installed):
   ```powershell
   # Download and install from https://rustup.rs/
   Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "rustup-init.exe"
   .\rustup-init.exe
   ```

2. **Clone Repository:**
   ```powershell
   git clone https://github.com/yourusername/tvpn.git
   cd tvpn
   ```

3. **Build Client and Server:**
   ```powershell
   cargo build --release
   ```

### Step 2: Deploy Server

Use the deployment script to automatically set up the server:

```powershell
.\tools\deploy_server\deploy-server.ps1 -ServerHost "your-server-ip" -ServerUser "root"
```

This script will:
- Copy server binary to `/opt/tvpn/`
- Create systemd service
- Enable IP forwarding
- Configure firewall
- Start the service

**Manual verification:**
```bash
# SSH to your server
ssh root@your-server-ip

# Check service status
systemctl status tvpn-server

# Check if listening
netstat -ulnp | grep tvpn
```

### Step 3: Run Client

On Windows, **run as Administrator:**

```powershell
# Navigate to project directory
cd C:\path\to\tvpn

# Run client (replace with your server IP)
.\target\release\tvpn-client.exe --server=YOUR_SERVER_IP:8080
```

### Step 4: Test Connection

1. **Start the client** (it will begin capturing and tunneling traffic)

2. **Test with ping:**
   ```powershell
   ping 8.8.8.8
   ```

3. **Check client output** - you should see:
   - Packets being captured
   - Encryption messages
   - Injection messages

4. **Check server logs:**
   ```bash
   journalctl -u tvpn-server -f
   ```

## Configuration

### Changing Server Port

**On server**, edit `/etc/systemd/system/tvpn-server.service`:
```ini
Environment=TVPN_PORT=9090
```

Then restart:
```bash
systemctl daemon-reload
systemctl restart tvpn-server
```

### Changing Pre-Shared Key

**⚠️ Important:** The pre-shared key is currently hardcoded in the source.

To change it:
1. Edit `src/common/crypto.rs`
2. Find the key initialization
3. Change the key string (must be same on client and server)
4. Rebuild both client and server
5. Redeploy

### Changing Traffic Filter

**On client**, edit `src/client/main.rs`:

Find the WinDivert filter:
```rust
let filter = format!("outbound && !loopback && (ip && (ip.DstAddr == 8.8.8.8 || ip.DstAddr == 34.117.59.81))");
```

Modify to capture different traffic:
```rust
// Capture all outbound traffic
"outbound && !loopback && ip"

// Capture specific destination
"outbound && ip.DstAddr == 1.1.1.1"

// Capture HTTP/HTTPS traffic
"outbound && (tcp.DstPort == 80 || tcp.DstPort == 443)"
```

Then rebuild the client.

## Troubleshooting

### Client Won't Start

**"Administrative privileges required":**
- Right-click `tvpn-client.exe`
- Select "Run as administrator"

**"Failed to open WinDivert":**
- WinDivert driver not installed (bundled with windivert crate)
- Antivirus blocking WinDivert
- Try rebooting Windows

### Server Won't Start

**Check logs:**
```bash
journalctl -u tvpn-server -n 50
```

**Common issues:**
- Port already in use (change TVPN_PORT)
- Firewall blocking UDP port
- Missing root privileges

### No Traffic Being Tunneled

**Check filter:**
```powershell
# Client output should show "Packet #1" messages
# If not, your traffic doesn't match the filter
```

**Verify server receives packets:**
```bash
# On server
journalctl -u tvpn-server -f
# Should show "Packet #1 from CLIENT_IP" messages
```

### Connection Issues

**Test server connectivity:**
```powershell
Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 8080
```

**Check firewall:**
```bash
# On server
ufw status
# Ensure port 8080/udp is allowed
```

## Uninstallation

### Client
Simply delete the `tvpn` directory. No system changes are made.

### Server
```bash
# Stop and disable service
systemctl stop tvpn-server
systemctl disable tvpn-server

# Remove files
rm /etc/systemd/system/tvpn-server.service
rm -rf /opt/tvpn

# Reload systemd
systemctl daemon-reload
```

## Next Steps

- Read [User Guide](user-guide.md) for usage instructions
- Review [Architecture](architecture.md) to understand how it works
- Check [Troubleshooting](troubleshooting.md) for common issues

## Security Warning

⚠️ **This is educational software only!**

- Uses hardcoded pre-shared key
- No perfect forward secrecy
- Limited to specific traffic patterns
- Single-user design only

**Do not use for sensitive data or production environments.**
