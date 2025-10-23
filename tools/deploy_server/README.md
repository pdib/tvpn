# TVPN Server Deployment

PowerShell script for deploying TVPN server to Linux via SSH.

## Overview

The `deploy-server.ps1` script automates the deployment of the TVPN server from a Windows development machine to a remote Linux server.

**Location:** `c:\code\tvpn\tools\deploy_server\deploy-server.ps1`

## Prerequisites

### On Windows (your machine)

- PowerShell 5.1 or later
- SSH client (built into Windows 10/11)
- Rust toolchain (for building server binary)

### On Linux server

- Ubuntu 20.04+ or Debian 11+ (or compatible)
- SSH access with root or sudo privileges
- Build dependencies will be installed automatically

## Quick Start

```powershell
# From project root
cd C:\code\tvpn\tools\deploy_server

# Deploy to your server
.\deploy-server.ps1 -ServerHost "203.0.113.10" -ServerUser "root"

# Or with custom SSH key
.\deploy-server.ps1 -ServerHost "203.0.113.10" -ServerUser "ubuntu" -SshKey "~\.ssh\mykey.pem"
```

## Script Parameters

### Required

- **`-ServerHost`** - IP address or hostname of Linux server
- **`-ServerUser`** - SSH username (must have sudo or be root)

### Optional

- **`-SshKey`** - Path to SSH private key (default: password auth)
- **`-ServerPort`** - SSH port (default: 22)
- **`-InstallPath`** - Server installation directory (default: `/opt/tvpn`)

## What the Script Does

### Phase 1: Build Server Binary

```powershell
# Compiles server for Linux target
cargo build --release --bin tvpn-server --target x86_64-unknown-linux-gnu
```

**Output:** `target/x86_64-unknown-linux-gnu/release/tvpn-server`

### Phase 2: Transfer Files

Uploads via SCP:
- Server binary (`tvpn-server`)
- systemd service file (`tvpn-server.service`)
- Installation script (`install.sh`)

**Destination:** `/tmp/tvpn-deploy/` on server

### Phase 3: Remote Installation

Executes on server:
```bash
# Install dependencies
apt-get update
apt-get install -y libpcap-dev

# Create installation directory
mkdir -p /opt/tvpn

# Copy binary
cp /tmp/tvpn-deploy/tvpn-server /opt/tvpn/
chmod +x /opt/tvpn/tvpn-server

# Install systemd service
cp /tmp/tvpn-deploy/tvpn-server.service /etc/systemd/system/
systemctl daemon-reload
systemctl enable tvpn-server
systemctl start tvpn-server
```

### Phase 4: Verification

```bash
# Check service status
systemctl status tvpn-server

# Show recent logs
journalctl -u tvpn-server --no-pager -n 20
```

## Usage Examples

### Deploy to root user

```powershell
.\deploy-server.ps1 -ServerHost "203.0.113.10" -ServerUser "root"
```

### Deploy with SSH key

```powershell
.\deploy-server.ps1 `
    -ServerHost "203.0.113.10" `
    -ServerUser "ubuntu" `
    -SshKey "C:\Users\You\.ssh\aws-key.pem"
```

### Deploy to custom path

```powershell
.\deploy-server.ps1 `
    -ServerHost "203.0.113.10" `
    -ServerUser "root" `
    -InstallPath "/usr/local/tvpn"
```

### Deploy to non-standard SSH port

```powershell
.\deploy-server.ps1 `
    -ServerHost "203.0.113.10" `
    -ServerUser "root" `
    -ServerPort 2222
```

## After Deployment

### Verify Server is Running

```bash
# SSH to server
ssh root@203.0.113.10

# Check service status
systemctl status tvpn-server

# Expected output:
# ● tvpn-server.service - TVPN Server
#    Loaded: loaded (/etc/systemd/system/tvpn-server.service; enabled)
#    Active: active (running) since ...
```

### View Logs

```bash
# Follow logs in real-time
journalctl -u tvpn-server -f

# Last 50 lines
journalctl -u tvpn-server -n 50

# Since last boot
journalctl -u tvpn-server -b
```

### Test Connectivity

```bash
# Check if server is listening
netstat -ulnp | grep 8080

# Expected:
# udp6  0  0 :::8080  :::*  <pid>/tvpn-server

# Test with tcpdump
tcpdump -i any udp port 8080
```

## Server Configuration

### Change Port

Edit service file on server:
```bash
sudo nano /etc/systemd/system/tvpn-server.service

# Change:
Environment=TVPN_PORT=8080

# To:
Environment=TVPN_PORT=9999

# Reload and restart
sudo systemctl daemon-reload
sudo systemctl restart tvpn-server
```

### Change Log Level

```bash
sudo nano /etc/systemd/system/tvpn-server.service

# Change:
Environment=RUST_LOG=info

# To:
Environment=RUST_LOG=debug

# Reload and restart
sudo systemctl daemon-reload
sudo systemctl restart tvpn-server
```

### Change Network Interface

Edit `/opt/tvpn/tvpn-server` command line args or rebuild with different interface hardcoded.

## Troubleshooting

### "SSH connection failed"

**Check:**
- Server IP is reachable: `ping 203.0.113.10`
- SSH port is open: `Test-NetConnection -ComputerName 203.0.113.10 -Port 22`
- SSH key permissions: `icacls .\mykey.pem` (should be read-only)
- Username/password correct

### "Build failed"

**Check:**
- Rust installed: `cargo --version`
- Linux target installed: `rustup target add x86_64-unknown-linux-gnu`
- Dependencies available (build.rs downloads WinDivert, but server needs libpcap)

**Fix:**
```powershell
rustup target add x86_64-unknown-linux-gnu
cargo clean
.\deploy-server.ps1 -ServerHost "..." -ServerUser "..."
```

### "Permission denied"

**Check:**
- User has sudo access
- User can write to `/opt/tvpn`
- User can manage systemd services

**Try:**
```powershell
# Use root user
.\deploy-server.ps1 -ServerHost "..." -ServerUser "root"
```

### "Service fails to start"

**Check server logs:**
```bash
journalctl -u tvpn-server --no-pager -n 50

# Common errors:
# - "Permission denied" → Not running as root
# - "Failed to open raw socket" → Need root privileges
# - "Failed to open pcap" → Missing libpcap-dev
# - "Address already in use" → Port 8080 taken
```

**Fix:**
```bash
# Reinstall dependencies
sudo apt-get install -y libpcap-dev

# Check port availability
sudo netstat -ulnp | grep 8080

# Restart service
sudo systemctl restart tvpn-server
```

## Updating the Server

To redeploy after code changes:

```powershell
# Just run the script again
.\deploy-server.ps1 -ServerHost "203.0.113.10" -ServerUser "root"

# It will:
# 1. Rebuild binary with your changes
# 2. Upload new binary
# 3. Restart service
```

## Manual Deployment

If you prefer manual steps:

```powershell
# 1. Build binary
cargo build --release --bin tvpn-server --target x86_64-unknown-linux-gnu

# 2. Copy to server
scp target\x86_64-unknown-linux-gnu\release\tvpn-server root@203.0.113.10:/opt/tvpn/

# 3. Copy service file
scp tools\deploy_server\tvpn-server.service root@203.0.113.10:/etc/systemd/system/

# 4. SSH and install
ssh root@203.0.113.10

apt-get install -y libpcap-dev
chmod +x /opt/tvpn/tvpn-server
systemctl daemon-reload
systemctl enable tvpn-server
systemctl start tvpn-server
```

## Uninstalling

```bash
# Stop and disable service
sudo systemctl stop tvpn-server
sudo systemctl disable tvpn-server

# Remove files
sudo rm /etc/systemd/system/tvpn-server.service
sudo rm -rf /opt/tvpn

# Reload systemd
sudo systemctl daemon-reload
```

## Next Steps

After successful deployment:

1. **Configure client** - Set server IP in client config
2. **Test connection** - Run client and verify tunnel works
3. **Monitor logs** - Watch for errors or issues
4. **Secure server** - Configure firewall, limit SSH access

See [Server Setup](../docs/server-setup.md) for detailed server configuration.
