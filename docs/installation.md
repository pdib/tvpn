# TVPN Installation Guide

This guide will walk you through building and installing TVPN, a custom VPN implementation written in Rust.

## Prerequisites

### Server Requirements
- Linux VM or VPS (Ubuntu 20.04+ or Debian 11+ recommended)
- Minimum 1 GB RAM, 10 GB disk space
- Root access or sudo privileges
- Public IP address
- Rust toolchain for building

### Client Requirements
- Windows 10 or Windows 11 (64-bit)
- Administrator privileges for packet capture
- Rust toolchain for building
- Npcap driver for packet capture

## Installation Overview

The installation process consists of three main steps:
1. **Build from Source** - Compile the Rust binaries
2. **Server Setup** - Deploy and configure the server
3. **Client Setup** - Install packet capture driver and configure client

## Step 1: Build from Source

### 1.1 Install Rust

On both Windows and Linux:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 1.2 Clone Repository

```bash
git clone https://github.com/yourusername/tvpn.git
cd tvpn
```

### 1.3 Build Server (Linux)

```bash
# Build server binary
cargo build --release --bin tvpn-server

# Install to system
sudo cp target/release/tvpn-server /usr/local/bin/
sudo chmod +x /usr/local/bin/tvpn-server
```

### 1.4 Build Client (Windows)

```powershell
# Build client binary
cargo build --release --bin tvpn-client

# Client binary will be at target\release\tvpn-client.exe
```

## Step 2: Server Setup

### 2.1 Install Dependencies

```bash
# Install required packages
sudo apt update
sudo apt install -y iproute2 iptables

# Create TUN interface
sudo ip tuntap add mode tun dev tun0
sudo ip addr add 10.8.0.1/24 dev tun0
sudo ip link set tun0 up
```

### 2.2 Configure Firewall

```bash
# Allow UDP traffic on VPN port
sudo ufw allow 51820/udp

# Enable IP forwarding
echo 'net.ipv4.ip_forward=1' | sudo tee -a /etc/sysctl.conf
sudo sysctl -p

# Configure NAT
sudo iptables -t nat -A POSTROUTING -s 10.8.0.0/24 -o eth0 -j MASQUERADE
sudo iptables -A FORWARD -i tun0 -o eth0 -j ACCEPT
sudo iptables -A FORWARD -i eth0 -o tun0 -j ACCEPT

# Save iptables rules
sudo iptables-save | sudo tee /etc/iptables/rules.v4
```

### 2.3 Create Configuration

```bash
# Create configuration directory
sudo mkdir -p /etc/tvpn

# Create server configuration
sudo tee /etc/tvpn/server.toml << 'EOF'
[server]
listen_port = 51820
tun_interface = "tun0"
tun_address = "10.8.0.1/24"

[security]
# Pre-shared key (Phase 1 - replace with proper key exchange later)
preshared_key = "your-secret-key-here-32-chars!!"

[logging]
level = "info"
EOF
```

### 2.4 Create Systemd Service

```bash
sudo tee /etc/systemd/system/tvpn-server.service << 'EOF'
[Unit]
Description=TVPN Server
After=network.target

[Service]
Type=simple
User=root
ExecStart=/usr/local/bin/tvpn-server --config /etc/tvpn/server.toml
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
EOF

# Enable and start service
sudo systemctl daemon-reload
sudo systemctl enable tvpn-server
sudo systemctl start tvpn-server
```

## Step 3: Client Setup

### 3.1 Install Npcap Driver

Download and install Npcap from [npcap.com](https://npcap.com/):
1. Download Npcap installer
2. Run as Administrator
3. Select "Install in WinPcap API-compatible Mode"

### 3.2 Configure Client

Create client configuration:
```powershell
# Create configuration directory
New-Item -Path "C:\TVPN" -ItemType Directory -Force

# Create client configuration
@"
[client]
server_address = "YOUR_SERVER_IP:51820"
capture_interface = "auto"  # Auto-detect primary interface

[security]
# Must match server pre-shared key
preshared_key = "your-secret-key-here-32-chars!!"

[logging]
level = "info"
"@ | Out-File -FilePath "C:\TVPN\client.toml" -Encoding UTF8
```

Replace `YOUR_SERVER_IP` with your actual server IP address.

## Step 4: Testing

### 4.1 Test Server

On the server:
```bash
# Check service status
sudo systemctl status tvpn-server

# Check if listening on correct port
sudo netstat -ulnp | grep 51820

# Check TUN interface
ip addr show tun0
```

### 4.2 Test Client Connection

On Windows (run as Administrator):
```powershell
# Test client can reach server
Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 51820

# Start client (run as Administrator)
cd C:\path\to\tvpn
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml
```

### 4.3 Verify Traffic Routing

Test if traffic goes through VPN:
```powershell
# Before starting client - check IP
Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing

# After starting client - should show server IP
Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing
```

## Troubleshooting

### Server Issues

**Service won't start:**
```bash
# Check logs
sudo journalctl -u tvpn-server -f

# Check TUN interface
ip addr show tun0

# Check firewall
sudo ufw status
```

**Can't create TUN interface:**
```bash
# Check if TUN module is loaded
lsmod | grep tun

# Load TUN module if needed
sudo modprobe tun
```

### Client Issues

**Permission denied:**
- Ensure running as Administrator
- Check Npcap is installed correctly

**Can't capture packets:**
```powershell
# List available interfaces
.\target\release\tvpn-client.exe --list-interfaces

# Check Npcap service
Get-Service npf
```

**No internet after starting client:**
- Check server is running and reachable
- Verify pre-shared keys match
- Check firewall allows UDP 51820

## Security Notes

⚠️ **Phase 1 Security Limitations:**
- Uses pre-shared key (not ideal for production)
- No forward secrecy
- Basic encryption implementation

**Future improvements:**
- Proper key exchange (Diffie-Hellman)
- Certificate-based authentication  
- Perfect forward secrecy

## Next Steps

After successful installation:
1. Read the [User Guide](user-guide.md) for daily usage
2. Review [Architecture](architecture.md) to understand internals
3. Check [Security Guide](security.md) for limitations and best practices

## Step 2: Certificate Management

### 2.1 Generate Certificates

The setup script automatically generates:
- Root CA certificate
- Server certificate
- Initial client certificate

### 2.2 Download Client Certificate

From your server, download the client certificate bundle:
```bash
# On the server
cd /etc/tvpn/certs
tar czf client-certs.tar.gz ca.crt client.crt client.key

# Download to your Windows machine
scp root@your-server-ip:/etc/tvpn/certs/client-certs.tar.gz .
```

## Step 3: Client Installation

### 3.1 Install Rust (if not already installed)

Download and install Rust from [rustup.rs](https://rustup.rs/):
```powershell
# In PowerShell
Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "rustup-init.exe"
.\rustup-init.exe
```

### 3.2 Build Client Tools

```powershell
# Clone the project
git clone https://github.com/yourusername/tvpn.git
cd tvpn

# Build client tools
cargo build --release --bin tvpn-client
```

### 3.3 Install Certificates

Extract and install the certificates:
```powershell
# Extract certificates
tar -xzf client-certs.tar.gz

# Run certificate installer (requires admin privileges)
.\target\release\tvpn-client.exe install-certs --cert-bundle client-certs
```

### 3.4 Configure Windows VPN

Run the VPN configuration tool:
```powershell
.\target\release\tvpn-client.exe configure --server-ip YOUR_SERVER_IP
```

This will:
- Create a VPN connection profile in Windows
- Configure authentication settings
- Set up routing rules

## Step 4: Verification

### 4.1 Test Server Status

On the server, check if the service is running:
```bash
systemctl status tvpn-server
sudo ipsec status
```

### 4.2 Test Client Connection

On Windows:
1. Open **Settings** → **Network & Internet** → **VPN**
2. Find "TVPN Connection" and click **Connect**
3. Check your IP address: `curl ifconfig.me`

### 4.3 Verify Traffic Routing

Confirm traffic is routing through the VPN:
```powershell
# Check external IP (should show server IP)
Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing

# Test DNS resolution
nslookup google.com
```

## Troubleshooting Installation

### Common Server Issues

**Service won't start:**
```bash
# Check logs
journalctl -u tvpn-server -f
sudo ipsec statusall
```

**Firewall issues:**
```bash
# Check firewall status
ufw status
iptables -L
```

### Common Client Issues

**Certificate installation fails:**
- Ensure running as Administrator
- Check Windows Certificate Store

**VPN connection fails:**
- Verify server IP is correct
- Check firewall settings on both ends
- Ensure ports UDP 500 and 4500 are open

## Post-Installation

### Security Hardening

1. **Change default passwords** (if any)
2. **Configure automatic updates**:
   ```bash
   apt install unattended-upgrades
   dpkg-reconfigure unattended-upgrades
   ```
3. **Set up log monitoring**
4. **Regular certificate renewal** (certificates expire in 1 year)

### Maintenance

- **Server logs**: `/var/log/tvpn/`
- **Configuration**: `/etc/tvpn/`
- **Systemd service**: `systemctl [start|stop|restart] tvpn-server`

## Next Steps

After successful installation:
1. Read the [User Guide](user-guide.md) for daily usage
2. Review [Security Guidelines](security.md)
3. Set up [monitoring and maintenance](troubleshooting.md)

## Support

If you encounter issues during installation:
1. Check the [Troubleshooting Guide](troubleshooting.md)
2. Review [FAQ](faq.md)
3. Check server and client logs for error messages
