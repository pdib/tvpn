# TVPN User Guide

This guide covers daily usage of TVPN, including connecting, disconnecting, monitoring, and troubleshooting your VPN connection.

## Quick Start

### Connecting to VPN

#### Method 1: TVPN Client (Recommended)
1. **Open PowerShell as Administrator**
   - Press `Win + X` and select "Windows PowerShell (Admin)"
   - Or search for PowerShell, right-click and "Run as administrator"

2. **Navigate to TVPN directory:**
   ```powershell
   cd C:\path\to\tvpn
   ```

3. **Start the client:**
   ```powershell
   .\target\release\tvpn-client.exe --config C:\TVPN\client.toml
   ```

4. **Wait for connection:**
   - Client will show connection progress
   - Look for "Connected" and tunnel statistics

#### Method 2: Background Service
```powershell
# Start as background service
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --daemon

# Check status
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --status
```

#### Method 3: Quick Connect Script
```powershell
# Create and run quick connect script
.\scripts\quick-connect.ps1
```

### Verifying Connection

Once connected, verify your VPN is working:

1. **Check connection status:**
   ```powershell
   # In another PowerShell window
   .\target\release\tvpn-client.exe --config C:\TVPN\client.toml --status
   ```

2. **Check your IP address:**
   - Visit [whatismyipaddress.com](https://whatismyipaddress.com)
   - The displayed IP should match your server's IP address

3. **Command line verification:**
   ```powershell
   # Check external IP
   Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing
   
   # Check traffic statistics
   .\target\release\tvpn-client.exe --config C:\TVPN\client.toml --stats
   ```

### Disconnecting

#### Method 1: Stop Client
1. **In the client PowerShell window:** Press `Ctrl + C`
2. **Or close the PowerShell window**

#### Method 2: Command Line
```powershell
# Stop client from another window
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --stop
```

## Daily Usage Scenarios

### Scenario 1: General Web Browsing

**When to use:** Regular internet browsing, social media, online shopping

**Steps:**
1. Start TVPN client as Administrator
2. Wait for "Connected" status
3. Browse normally - all captured traffic is routed through VPN
4. Stop client when done

**What to expect:**
- Slightly slower connection speed (5-20% overhead)
- Your location appears as the server location
- Improved privacy and security for captured traffic

**Note:** TVPN Phase 1 captures and tunnels specific traffic patterns, not all system traffic like traditional VPNs.

### Scenario 2: Secure Communications

**When to use:** Accessing sensitive websites, online banking, work resources

**Steps:**
1. Start TVPN client as Administrator
2. Verify connection is active (check status and IP)
3. Access sensitive sites through captured traffic
4. Keep VPN connected throughout session

**Important notes:**
- Verify which traffic is being captured (check logs)
- Use HTTPS websites whenever possible
- Monitor connection status regularly

### Scenario 3: Learning VPN Protocols

**When to use:** Understanding VPN internals, testing implementations

**Steps:**
1. Start TVPN client with debug logging:
   ```powershell
   .\target\release\tvpn-client.exe --config C:\TVPN\client.toml --verbose
   ```
2. Monitor packet capture and encryption in real-time
3. Analyze logs and traffic patterns
4. Test different scenarios

**Educational benefits:**
- See UDP tunnel packets in action
- Understand encryption/decryption process
- Learn about packet capture mechanisms
- Observe VPN protocol behavior

### Scenario 4: Public Wi-Fi Usage

**When to use:** Coffee shops, airports, hotels, any untrusted network

**Steps:**
1. Connect to public Wi-Fi
2. **Immediately** start TVPN client
3. Verify connection is active
4. Browse safely (traffic captured by TVPN is protected)

**Critical security note:**
- Only traffic captured by TVPN is protected
- Other system traffic may still be exposed
- Consider using additional security measures

## Monitoring Your Connection

### Real-time Status Checking

#### Quick Status Check
```powershell
# Basic status
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --status

# Detailed information with statistics
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --stats
```

#### Network Information
```powershell
# Check IP address
Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing

# Check active connections
netstat -an | findstr ":51820"

# Check TVPN process
Get-Process | Where-Object {$_.ProcessName -like "*tvpn*"}
```

### Understanding Connection Status

#### Connection States
- **Disconnected:** No VPN connection active
- **Connecting:** VPN is attempting to establish connection with server
- **Connected:** UDP tunnel is active and routing captured traffic
- **Reconnecting:** VPN lost connection and is attempting to restore
- **Error:** Connection failed due to authentication or network issue

#### Status Indicators

**TVPN Client Output:**
```
Status: Connected
Server: 203.0.113.10:51820
Local tunnel IP: 10.8.0.2
Connected since: 2025-07-13 09:15:23
Packets captured: 1,523
Data transferred: 45.2 MB up, 123.7 MB down
Encryption: AES-GCM-256
```

**Windows Task Manager:**
- Look for `tvpn-client.exe` process
- Monitor CPU and network usage

### Performance Monitoring

#### Speed Testing
```powershell
# Test speed without VPN (disconnect first)
.\target\release\tvpn-client.exe disconnect
# Use online speed test

# Test speed with VPN
.\target\release\tvpn-client.exe connect
# Use same online speed test for comparison
```

#### Connection Quality
```powershell
# Ping test to server
ping YOUR_SERVER_IP

# Trace route to external site
tracert google.com

# DNS resolution test
nslookup google.com
```

## Advanced Usage

### Automatic Connection on Startup

#### Create Startup Script
1. **Create a PowerShell script:**
   ```powershell
   # Save as C:\TVPN\auto-connect.ps1
   Start-Sleep 30  # Wait for network to initialize
   & "C:\path\to\tvpn-client.exe" connect
   ```

2. **Add to Windows startup:**
   - Press `Win + R`, type `shell:startup`
   - Create shortcut to your script

#### Task Scheduler Method
1. **Open Task Scheduler**
2. **Create Basic Task:**
   - Name: "TVPN Auto Connect"
   - Trigger: "When I log on"
   - Action: Start program
   - Program: `powershell.exe`
   - Arguments: `-File "C:\TVPN\auto-connect.ps1"`

### Connection Scripts

#### Smart Connect Script
```powershell
# smart-connect.ps1
$status = & ".\target\release\tvpn-client.exe" status
if ($status -notlike "*Connected*") {
    Write-Host "Connecting to VPN..."
    & ".\target\release\tvpn-client.exe" connect
    Start-Sleep 5
    $newStatus = & ".\target\release\tvpn-client.exe" status
    if ($newStatus -like "*Connected*") {
        Write-Host "Successfully connected to VPN"
        # Check IP
        $ip = Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing
        Write-Host "Your IP address is: $($ip.Content)"
    } else {
        Write-Host "Failed to connect to VPN"
    }
} else {
    Write-Host "Already connected to VPN"
}
```

#### Disconnect and Clean Script
```powershell
# disconnect-clean.ps1
Write-Host "Disconnecting VPN..."
& ".\target\release\tvpn-client.exe" disconnect

Write-Host "Clearing DNS cache..."
ipconfig /flushdns

Write-Host "Resetting network adapters..."
& ".\target\release\tvpn-client.exe" reset-network

Write-Host "VPN disconnected and network reset complete"
```

### Kill Switch Usage

The kill switch prevents internet access when VPN is disconnected, ensuring no traffic leaks.

#### Enable Kill Switch
```powershell
# Enable kill switch
.\target\release\tvpn-client.exe configure-killswitch --enable

# Verify kill switch status
.\target\release\tvpn-client.exe killswitch-status
```

#### Disable Kill Switch
```powershell
# Disable kill switch (restores normal internet)
.\target\release\tvpn-client.exe configure-killswitch --disable
```

**Important:** When kill switch is enabled, you must be connected to VPN to access the internet.

### Multiple Server Configurations

If you have multiple TVPN servers:

#### Add Additional Server
```powershell
# Configure second server
.\target\release\tvpn-client.exe configure --server-ip SECOND_SERVER_IP --connection-name "TVPN-Server2"
```

#### Switch Between Servers
```powershell
# Disconnect current
.\target\release\tvpn-client.exe disconnect

# Connect to specific server
.\target\release\tvpn-client.exe connect --connection "TVPN-Server2"
```

## Troubleshooting Common Issues

### Connection Problems

#### "Connection failed" or "Can't connect"
1. **Check server status:**
   ```powershell
   ping YOUR_SERVER_IP
   Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 500
   ```

2. **Verify certificates:**
   ```powershell
   .\target\release\tvpn-client.exe list-certs
   ```

3. **Reset connection:**
   ```powershell
   .\target\release\tvpn-client.exe disconnect
   .\target\release\tvpn-client.exe reset-network
   .\target\release\tvpn-client.exe connect
   ```

#### "Connected but no internet"
1. **Check DNS:**
   ```powershell
   nslookup google.com
   ipconfig /flushdns
   ```

2. **Check routing:**
   ```powershell
   route print | findstr "0.0.0.0"
   ```

3. **Reset network configuration:**
   ```powershell
   .\target\release\tvpn-client.exe reset-network
   ```

### Performance Issues

#### Slow connection speeds
1. **Test without VPN:**
   - Disconnect VPN and test speed
   - Compare with VPN connected

2. **Check server load:**
   - Monitor server CPU and network usage
   - Consider off-peak usage times

3. **Optimize settings:**
   ```powershell
   # Check current settings
   .\target\release\tvpn-client.exe info
   
   # Try different DNS servers
   .\target\release\tvpn-client.exe configure-dns --servers "1.1.1.1,8.8.8.8"
   ```

#### Frequent disconnections
1. **Check network stability:**
   ```powershell
   ping -t YOUR_SERVER_IP
   ```

2. **Review event logs:**
   ```powershell
   Get-WinEvent -LogName "Application" | Where-Object {$_.ProviderName -like "*VPN*"} | Select-Object -First 5
   ```

3. **Enable auto-reconnect:**
   ```powershell
   .\target\release\tvpn-client.exe configure --auto-reconnect
   ```

## Security Best Practices

### Pre-connection Checks
1. **Verify server identity** before connecting
2. **Check certificate validity** regularly
3. **Ensure you're on a trusted network** before establishing VPN

### During Use
1. **Monitor connection status** regularly
2. **Use HTTPS websites** when possible
3. **Avoid sensitive activities** on public networks even with VPN

### Post-connection
1. **Verify your IP** has changed to server IP
2. **Test for DNS leaks** using online tools
3. **Monitor unusual activity** on your accounts

### Regular Maintenance
1. **Update client tools** monthly
2. **Check certificate expiration** quarterly
3. **Review server logs** for security events
4. **Test kill switch functionality** periodically

## Getting Help

### Self-Diagnosis
```powershell
# Generate comprehensive diagnostic report
.\target\release\tvpn-client.exe diagnose --output "tvpn-diagnostic.txt"
```

### Log Locations
- **Client logs:** `%APPDATA%\TVPN\logs\`
- **Windows VPN logs:** Event Viewer → Applications and Services Logs → Microsoft → Windows → VPN
- **Connection history:** Windows Settings → Network & Internet → VPN → Advanced options

### Useful Commands
```powershell
# Complete status overview
.\target\release\tvpn-client.exe info --verbose

# Network adapter information
Get-NetAdapter | Where-Object {$_.InterfaceDescription -like "*VPN*"}

# Current routes
route print | findstr "10.8.0"

# DNS configuration
ipconfig /all | findstr "DNS"
```

## Tips for Optimal Experience

### Connection Management
- **Connect before** starting sensitive activities
- **Disconnect** when not needed to save bandwidth
- **Use auto-connect** for consistent protection

### Performance Optimization
- **Choose geographically close servers** for better speed
- **Use wired connections** when possible for stability
- **Close unnecessary applications** to reduce bandwidth usage

### Security Habits
- **Always verify** connection before sensitive activities
- **Use strong authentication** for all online accounts
- **Keep software updated** for latest security patches
- **Monitor account activity** for unusual patterns

This user guide should cover most daily usage scenarios. For technical issues, refer to the [Troubleshooting Guide](troubleshooting.md) or [FAQ](faq.md).
