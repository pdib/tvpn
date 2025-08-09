# TVPN Client Setup Guide

This guide will help you set up the TVPN client on your Windows machine to connect to your custom TVPN server.

## Prerequisites

### System Requirements
- Windows 10 or Windows 11 (64-bit)
- Administrator privileges (required for packet capture)
- Active internet connection
- Rust development environment (for building client tools)

### Server Requirements
- TVPN server must be running and accessible on UDP port 51820
- Pre-shared key from server configuration
- Server IP address

## Installation Steps

### Step 1: Install Rust Development Environment

If you don't have Rust installed:

1. **Download Rust installer:**
   - Visit [rustup.rs](https://rustup.rs/)
   - Download the Windows installer

2. **Run the installer:**
   ```powershell
   # Download and run rustup-init.exe
   Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "rustup-init.exe"
   .\rustup-init.exe
   ```

3. **Restart your PowerShell** to update PATH

4. **Verify installation:**
   ```powershell
   rustc --version
   cargo --version
   ```

### Step 2: Install Npcap Driver

TVPN requires Npcap for packet capture on Windows:

1. **Download Npcap:**
   - Go to [npcap.com](https://npcap.com/)
   - Download the latest version

2. **Install Npcap:**
   - Run installer as Administrator
   - **Important:** Check "Install Npcap in WinPcap API-compatible Mode"
   - Complete installation and reboot if prompted

3. **Verify installation:**
   ```powershell
   # Check if Npcap service is running
   Get-Service npf
   ```

### Step 3: Build TVPN Client

1. **Clone the repository:**
   ```powershell
   git clone https://github.com/yourusername/tvpn.git
   cd tvpn
   ```

2. **Build the client:**
   ```powershell
   cargo build --release --bin tvpn-client
   ```

3. **Verify build:**
   ```powershell
   .\target\release\tvpn-client.exe --version
   ```

### Step 4: Get Pre-Shared Key from Server

You need the pre-shared key that was generated during server setup:

1. **On the server**, get the key:
   ```bash
   # View the key from server configuration
   sudo grep preshared_key /etc/tvpn/server.toml
   ```

2. **Copy the key** - you'll need it for client configuration

### Step 5: Configure TVPN Client

#### Create Client Configuration

```powershell
# Create configuration directory
New-Item -Path "C:\TVPN" -ItemType Directory -Force

# Create client configuration file
@"
[client]
# Server connection details
server_address = "YOUR_SERVER_IP:51820"

# Network interface to capture (auto-detect primary interface)
capture_interface = "auto"

# Local virtual IP (assigned by server)
virtual_ip = "10.8.0.2"

[security]
# Pre-shared key (must match server)
preshared_key = "PASTE_YOUR_PRESHARED_KEY_HERE"

# Encryption settings
cipher = "aes-256-gcm"
auth_tag_size = 16

[logging]
level = "info"
file = "C:\TVPN\client.log"

[network]
# DNS servers to use when connected
dns_servers = ["1.1.1.1", "8.8.8.8"]

# Routes to capture (empty = capture all traffic)
capture_routes = []
"@ | Out-File -FilePath "C:\TVPN\client.toml" -Encoding UTF8
```

**Replace these values:**
- `YOUR_SERVER_IP` with your actual server IP
- `PASTE_YOUR_PRESHARED_KEY_HERE` with the key from your server

#### List Network Interfaces (Optional)

To see available network interfaces:
```powershell
# List interfaces for manual configuration
.\target\release\tvpn-client.exe --list-interfaces
```

## Configuration Verification

### Step 1: Test Client Binary

```powershell
# Test client can read configuration
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --test-config
```

### Step 2: Test Server Connectivity

```powershell
# Test UDP connectivity to server
Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 51820

# Test with TVPN client
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --test-connection
```

### Step 3: Test Packet Capture

```powershell
# Test packet capture (run as Administrator)
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --test-capture
```

## Running TVPN Client

### Start the VPN Connection

**Always run as Administrator** (required for packet capture):

```powershell
# Start TVPN client
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml
```

The client will:
1. **Connect to server** and establish encrypted tunnel
2. **Start packet capture** on your primary network interface
3. **Route traffic** through the VPN tunnel
4. **Show connection status** and statistics

### Verify VPN is Working

1. **Check your IP address:**
   ```powershell
   # Should show server IP, not your real IP
   Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing
   ```

2. **Test DNS resolution:**
   ```powershell
   # Should use VPN DNS servers
   nslookup google.com
   ```

3. **Check connection status:**
   ```powershell
   # In another PowerShell window
   .\target\release\tvpn-client.exe --config C:\TVPN\client.toml --status
   ```

### Stop the VPN Connection

```powershell
# Stop client (Ctrl+C in the running window, or)
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --stop
```

## Daily Usage

### Starting VPN
1. **Open PowerShell as Administrator**
2. **Navigate to TVPN directory:**
   ```powershell
   cd C:\path\to\tvpn
   ```
3. **Start client:**
   ```powershell
   .\target\release\tvpn-client.exe --config C:\TVPN\client.toml
   ```

### Checking Status
```powershell
# Connection status
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --status

# Traffic statistics
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --stats

# View logs
Get-Content C:\TVPN\client.log -Tail 20
```

### Stopping VPN
- **Ctrl+C** in the client window, or
- Close PowerShell window

## Troubleshooting

### Common Issues

#### "Permission denied" errors
**Solution:** Always run PowerShell as Administrator

#### "Failed to open capture device"
**Solutions:**
1. Verify Npcap is installed:
   ```powershell
   Get-Service npf
   ```
2. Restart Npcap service:
   ```powershell
   Restart-Service npf
   ```
3. Reboot system if needed

#### "Connection refused" to server
**Solutions:**
1. Check server is running:
   ```bash
   # On server
   sudo systemctl status tvpn-server
   ```
2. Check firewall allows UDP 51820:
   ```bash
   # On server
   sudo ufw status | grep 51820
   ```
3. Verify server IP and port in client config

#### "Authentication failed"
**Solution:** Verify pre-shared keys match:
```powershell
# Check client key
Get-Content C:\TVPN\client.toml | Select-String "preshared_key"
```
```bash
# Check server key
sudo grep preshared_key /etc/tvpn/server.toml
```

### Advanced Troubleshooting

#### Enable Debug Logging
```powershell
# Edit C:\TVPN\client.toml
# Change: level = "debug"

# Run with verbose output
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --verbose
```

#### Packet Capture Analysis
```powershell
# Capture traffic for analysis
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --capture-file C:\TVPN\debug.pcap
```

#### Test Without Packet Injection
```powershell
# Test tunnel without affecting system routing
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --test-mode
```

## Security Considerations

### Network Security
- **Always verify** you're connected to VPN before sensitive activities
- **Monitor logs** for unusual connection patterns  
- **Use HTTPS** websites when possible (defense in depth)

### System Security
- **Keep client updated** with latest version
- **Protect configuration file** - contains pre-shared key
- **Use strong passwords** for Windows account
- **Enable Windows Defender** or other antivirus

### VPN Limitations (Phase 1)
⚠️ **Current limitations:**
- Pre-shared key authentication (not ideal for production)
- No forward secrecy
- Basic encryption implementation

**Future improvements:**
- Proper key exchange protocol
- Certificate-based authentication
- Perfect forward secrecy

## Next Steps

After client setup:
1. Read [User Guide](user-guide.md) for daily usage tips
2. Review [Architecture](architecture.md) to understand how it works
3. Check [Security Guide](security.md) for current limitations
4. Set up monitoring and log rotation

## Troubleshooting

### Common Connection Issues

#### Issue: "The L2TP connection attempt failed"
**Solution:**
1. Verify certificates are properly installed
2. Check server IP address
3. Ensure ports 500 and 4500 are not blocked by firewall

```powershell
# Test connectivity to server
Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 500
Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 4500
```

#### Issue: "Certificate not found"
**Solution:**
1. Reinstall certificates:
   ```powershell
   .\target\release\tvpn-client.exe install-certs --cert-bundle client-certs --force
   ```

2. Verify certificate installation:
   ```powershell
   .\target\release\tvpn-client.exe list-certs
   ```

#### Issue: "Connected but no internet"
**Solution:**
1. Check DNS settings:
   ```powershell
   ipconfig /all
   ```

2. Test DNS resolution:
   ```powershell
   nslookup google.com
   ```

3. Reset network configuration:
   ```powershell
   .\target\release\tvpn-client.exe reset-network
   ```

### Diagnostic Commands

```powershell
# Generate diagnostic report
.\target\release\tvpn-client.exe diagnose --output "diagnostic-report.txt"

# Check Windows event logs
Get-WinEvent -LogName "Application" | Where-Object {$_.ProviderName -like "*VPN*"} | Select-Object -First 10

# Check network adapters
Get-NetAdapter | Where-Object {$_.InterfaceDescription -like "*VPN*"}
```

### Reset Configuration

If you need to completely reset the VPN configuration:

```powershell
# Remove VPN connection
.\target\release\tvpn-client.exe remove-connection

# Remove certificates
.\target\release\tvpn-client.exe remove-certs

# Reset network settings
.\target\release\tvpn-client.exe reset-network
```

## Security Considerations

### Certificate Management
- **Backup certificates** in a secure location
- **Set calendar reminders** for certificate expiration (1 year)
- **Never share** your private key files

### Network Security
- **Use kill switch** when maximum security is required
- **Monitor for DNS leaks** regularly
- **Disable IPv6** if not needed to prevent leaks

### System Security
- **Keep Windows updated** with latest security patches
- **Use Windows Defender** or other antivirus software
- **Enable Windows Firewall** when VPN is disconnected

## Maintenance

### Regular Tasks

1. **Weekly:**
   - Test VPN connection
   - Check for software updates
   - Verify external IP matches server

2. **Monthly:**
   - Check certificate expiration dates
   - Review connection logs
   - Test DNS leak protection

3. **Quarterly:**
   - Update client tools
   - Review security settings
   - Backup configuration

### Update Procedures

To update the TVPN client:

```powershell
# Pull latest code
git pull origin main

# Rebuild client
cargo build --release --bin tvpn-client

# Update configuration if needed
.\target\release\tvpn-client.exe update-config
```

## Next Steps

After client setup:
1. Review the [User Guide](user-guide.md) for daily usage tips
2. Read [Security Guidelines](security.md) for best practices
3. Set up [monitoring and alerts](troubleshooting.md)
4. Consider setting up automatic connection on startup

## Support

For client-specific issues:
1. Check [Troubleshooting Guide](troubleshooting.md)
2. Review [FAQ](faq.md)
3. Run diagnostic tools and check logs
4. Verify server is running and accessible
