# TVPN Client Setup Guide

Complete guide to setting up the Windows client.

## Prerequisites

### System Requirements

- **Operating System:** Windows 10/11 (64-bit)
- **Administrator Access:** Required (non-negotiable)
- **Network:** Internet connection
- **Firewall:** Must allow outbound UDP on port 8080

### Software Requirements

- **Rust toolchain:** Latest stable (1.70+)
- **WinDivert:** 2.2.0 or later
- **PowerShell:** 5.1 or later (built into Windows)

## Installation Steps

### 1. Install Rust

Download and run [rustup-init.exe](https://rustup.rs/):

```powershell
# Install Rust with default settings
rustup-init.exe

# After installation, restart PowerShell and verify
cargo --version
rustc --version
```

### 2. Install WinDivert

**Option A: Automatic (via build script)**

The client's `build.rs` automatically downloads WinDivert, but you may want to install it system-wide:

```powershell
# Download WinDivert 2.2.2
Invoke-WebRequest -Uri "https://github.com/basil00/Divert/releases/download/v2.2.2/WinDivert-2.2.2-A.zip" -OutFile "WinDivert.zip"

# Extract
Expand-Archive -Path "WinDivert.zip" -DestinationPath "C:\WinDivert"

# Add to PATH (optional)
$env:Path += ";C:\WinDivert\x64"
```

**Option B: Let build script handle it**

Just build the project - `build.rs` downloads WinDivert automatically.

### 3. Clone and Build TVPN

```powershell
# Clone repository
git clone https://github.com/yourusername/tvpn.git
cd tvpn

# Build client (release mode recommended)
cargo build --release --bin tvpn-client

# Binary location
.\target\release\tvpn-client.exe
```

## Configuration

### Server Address

Edit `src/client/main.rs` to set your server address:

```rust
let server_addr = "YOUR_SERVER_IP:8080"; // Change this!
```

**Then rebuild:**
```powershell
cargo build --release --bin tvpn-client
```

### Pre-Shared Key

The encryption key is in `src/common/crypto.rs`:

```rust
pub fn get_preshared_key() -> [u8; 32] {
    // Change this to match your server!
    *b"your-32-byte-key-here-change-it!"
}
```

**Critical:** Client and server must use the same key.

### WinDivert Filter

Edit `src/client/main.rs` to specify which traffic to tunnel:

```rust
let filter = "outbound and ip and (ip.DstAddr == 8.8.8.8 or ip.DstAddr == 34.117.59.81)";
```

**Filter syntax:** [WinDivert filter language](https://reqrypt.org/windivert-doc.html#filter_language)

**Examples:**

```rust
// Only tunnel traffic to specific IP
let filter = "outbound and ip and ip.DstAddr == 8.8.8.8";

// Tunnel all traffic to specific subnet
let filter = "outbound and ip and ip.DstAddr >= 10.0.0.0 and ip.DstAddr <= 10.255.255.255";

// Tunnel specific port
let filter = "outbound and tcp.DstPort == 443";

// Tunnel everything (dangerous!)
let filter = "outbound and ip";
```

## Running the Client

### Administrator Required

**The client MUST run as Administrator.**

```powershell
# Method 1: Right-click PowerShell → "Run as Administrator"
cd C:\code\tvpn
.\target\release\tvpn-client.exe

# Method 2: From elevated PowerShell
Start-Process powershell -Verb RunAs
cd C:\code\tvpn
.\target\release\tvpn-client.exe
```

### Startup Output

```
[2024-01-15T10:30:00Z INFO  tvpn_client] TVPN Client v0.1.0
[2024-01-15T10:30:00Z INFO  tvpn_client] Connecting to server: 203.0.113.10:8080
[2024-01-15T10:30:00Z INFO  tvpn_client] WinDivert filter: outbound and ip and (ip.DstAddr == 8.8.8.8 or ip.DstAddr == 34.117.59.81)
[2024-01-15T10:30:00Z INFO  tvpn_client] WinDivert handle opened successfully
[2024-01-15T10:30:00Z INFO  tvpn_client] Client ready, tunneling packets...
```

### Verification

Once running, test the tunnel:

```powershell
# Ping a tunneled destination (in separate window)
ping 8.8.8.8

# You should see:
# - Client logs showing intercepted packets
# - Server logs showing decrypted packets
# - Ping replies coming back
```

## Troubleshooting

### "Not running with administrator privileges"

**Problem:** Client exits immediately with error.

**Solution:**
```powershell
# Check if running as admin
[Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

# If False, restart PowerShell as Administrator
Start-Process powershell -Verb RunAs
```

### "Failed to open WinDivert handle"

**Possible causes:**

1. **Not Administrator:** See above
2. **WinDivert driver not installed:** Rebuild project to trigger build.rs
3. **Another WinDivert process:** Close other packet capture tools
4. **Antivirus blocking:** Temporarily disable or whitelist

**Fix:**
```powershell
# Reinstall WinDivert driver
cd target\release
.\WinDivert64.sys  # Should exist after build

# Rebuild project
cargo clean
cargo build --release --bin tvpn-client
```

### "No packets being captured"

**Problem:** Client runs but no traffic is intercepted.

**Check filter:**
```rust
// Too restrictive? Try broader filter
let filter = "outbound and ip";  // Captures ALL outbound IP traffic
```

**Verify traffic exists:**
```powershell
# Generate traffic to match filter
ping 8.8.8.8
curl http://34.117.59.81
```

### "Packets captured but no replies"

**Problem:** Outbound works, return traffic doesn't.

**Check:**

1. **Server running:** Is server actually receiving packets?
2. **Server filter:** Server must capture return traffic (src = your dest)
3. **NAT/Firewall:** Router may be blocking return UDP
4. **Client listening:** UDP socket bound to correct address?

**Debug:**
```powershell
# Client side - check UDP socket
netstat -an | Select-String "8080"

# Server side - verify traffic
sudo tcpdump -i any udp port 8080
```

### "Decryption errors"

**Problem:** Server logs "Failed to decrypt packet"

**Causes:**

1. **Key mismatch:** Client and server have different keys
2. **Corrupted packets:** Network issues
3. **Wrong nonce:** Bug in encryption code

**Fix:**
```powershell
# Verify keys match
# Client: src/common/crypto.rs
# Server: src/common/crypto.rs (must be identical)

# Rebuild both
cargo build --release --bin tvpn-client
cargo build --release --bin tvpn-server
```

## Windows Firewall Rules

Windows Firewall may block the client or tunneled traffic.

### Allow TVPN Client

```powershell
# Allow client executable
New-NetFirewallRule -DisplayName "TVPN Client" `
    -Direction Outbound `
    -Program "C:\code\tvpn\target\release\tvpn-client.exe" `
    -Action Allow

# Allow UDP port 8080 outbound
New-NetFirewallRule -DisplayName "TVPN Tunnel" `
    -Direction Outbound `
    -Protocol UDP `
    -LocalPort 8080 `
    -Action Allow
```

### Allow Return Traffic

```powershell
# Allow inbound UDP on ephemeral port (client's source port)
New-NetFirewallRule -DisplayName "TVPN Return" `
    -Direction Inbound `
    -Protocol UDP `
    -Action Allow
```

## Performance Tuning

### Release vs Debug Builds

**Always use release builds for real usage:**

```powershell
# Debug build (slow, verbose logging)
cargo build --bin tvpn-client

# Release build (fast, optimized)
cargo build --release --bin tvpn-client
```

Performance difference: ~10x faster encryption/decryption.

### Logging Levels

Control log verbosity:

```powershell
# Maximum verbosity (debug everything)
$env:RUST_LOG="debug"
.\target\release\tvpn-client.exe

# Info only (recommended)
$env:RUST_LOG="info"
.\target\release\tvpn-client.exe

# Warnings and errors only
$env:RUST_LOG="warn"
.\target\release\tvpn-client.exe

# Silence everything
$env:RUST_LOG="error"
.\target\release\tvpn-client.exe
```

## Uninstallation

```powershell
# Stop client (Ctrl+C)

# Remove build artifacts
cd C:\code\tvpn
cargo clean

# Remove WinDivert (if installed system-wide)
Remove-Item -Recurse "C:\WinDivert"

# Remove firewall rules
Remove-NetFirewallRule -DisplayName "TVPN Client"
Remove-NetFirewallRule -DisplayName "TVPN Tunnel"
Remove-NetFirewallRule -DisplayName "TVPN Return"

# Remove project
cd ..
Remove-Item -Recurse "tvpn"
```

## Security Considerations

### Pre-Shared Key

**Current implementation uses a hardcoded key!**

For production use:
- Use environment variable or config file
- Never commit keys to version control
- Rotate keys regularly
- Use strong random keys (32 bytes entropy)

### Administrator Privileges

Running as admin is powerful and dangerous:
- Client can intercept ALL traffic
- WinDivert driver has kernel access
- Only run trusted code as admin

### Network Exposure

Client listens on UDP socket for return traffic:
- Firewall should limit inbound access
- Only accepts packets from tunnel server
- Decryption provides some protection

## Next Steps

Once client is running:

1. **Test connectivity:** `ping 8.8.8.8`
2. **Monitor logs:** Watch for errors
3. **Check server:** Verify server receives packets
4. **Test return:** Ensure replies come back
5. **Add routes:** Tunnel more destinations (adjust filter)

See [User Guide](user-guide.md) for detailed usage instructions.
