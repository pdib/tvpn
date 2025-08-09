# TVPN Troubleshooting Guide

This guide helps you diagnose and resolve common issues with TVPN custom UDP tunnel implementation. Start with the appropriate section based on your problem.

## Quick Diagnosis

### Running Automatic Diagnostics

First, run the built-in diagnostic tools to identify common issues:

```powershell
# Test configuration file
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --test-config

# Test server connectivity 
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --test-connection

# Test packet capture capability
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --test-capture

# Generate comprehensive diagnostic report
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --diagnose
```

The diagnostic tools check:
- Configuration file syntax and values
- Network connectivity to server (UDP 51820)
- Npcap driver installation and functionality
- Pre-shared key configuration
- System permissions and requirements

## Connection Issues

### Issue: Cannot Connect to Server

#### Symptoms
- "Connection failed" or "Connection timeout" errors
- Client cannot establish UDP tunnel to server
- Server not responding to connection attempts

#### Troubleshooting Steps

**Step 1: Verify Server Connectivity**
```powershell
# Test basic connectivity to server
Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 51820

# Test with UDP specifically
Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 51820 -InformationLevel Detailed
```

**Step 2: Check Server Status**
```bash
# On the server
sudo systemctl status tvpn-server

# Check if server is listening on port 51820
sudo netstat -ulnp | grep :51820

# Check server logs
sudo journalctl -u tvpn-server -f
```

**Step 3: Verify Pre-shared Key**
```powershell
# Check client configuration
Get-Content C:\TVPN\client.toml | Select-String "preshared_key"
```
```bash
# Check server configuration
sudo grep preshared_key /etc/tvpn/server.toml
```

**Step 4: Windows Firewall Check**
```powershell
# Check Windows Firewall status
Get-NetFirewallProfile | Select-Object Name, Enabled

# Allow TVPN through firewall
New-NetFirewallRule -DisplayName "TVPN Client UDP" -Direction Outbound -Protocol UDP -RemotePort 51820 -Action Allow
```

**Step 5: Check Server Firewall**
```bash
# On server, check UFW status
sudo ufw status

# Allow TVPN port
sudo ufw allow 51820/udp

# Check iptables if not using UFW
sudo iptables -L | grep 51820
```

### Issue: Authentication Failed

#### Symptoms
- "Authentication failed" error messages
- Server rejects connection attempts
- Pre-shared key mismatch errors

#### Troubleshooting Steps

**Step 1: Verify Pre-shared Keys Match**
```powershell
# Display client key (first few characters)
$key = (Get-Content C:\TVPN\client.toml | Select-String "preshared_key").ToString().Split('"')[1]
Write-Host "Client key starts with: $($key.Substring(0,8))..."
```

```bash
# Display server key (first few characters)
sudo grep preshared_key /etc/tvpn/server.toml | cut -d'"' -f2 | cut -c1-8
```

**Step 2: Regenerate Keys if Needed**
```bash
# On server, generate new key
openssl rand -base64 32

# Update server configuration
sudo nano /etc/tvpn/server.toml
# Update preshared_key = "NEW_KEY_HERE"

# Restart server
sudo systemctl restart tvpn-server
```

```powershell
# Update client configuration
notepad C:\TVPN\client.toml
# Update preshared_key = "NEW_KEY_HERE"
```

**Step 3: Check Configuration File Syntax**
```powershell
# Test configuration syntax
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --test-config
```

### Issue: Connection Established but No Traffic**

#### Symptoms
- Client shows "Connected" status
- No packets being captured or tunneled
- Internet access unchanged

#### Troubleshooting Steps

**Step 1: Check Packet Capture Status**
```powershell
# Verify Npcap is running
Get-Service npf

# Check if packets are being captured
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --stats
```

**Step 2: Verify Network Interface**
```powershell
# List available network interfaces
Get-NetAdapter | Where-Object {$_.Status -eq "Up"} | Select-Object Name, InterfaceDescription

# Check which interface TVPN is monitoring
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --show-interface
```

**Step 3: Test Traffic Generation**
```powershell
# Generate test traffic while monitoring
# Start TVPN client in one window, then in another:
Invoke-WebRequest -Uri "http://httpbin.org/ip" -UseBasicParsing

# Check if packets were captured
.\target\release\tvpn-client.exe --config C:\TVPN\client.toml --stats
```

### Issue: Frequent Disconnections

#### Symptoms
- VPN connects successfully but disconnects after a few minutes
- "Reconnecting" messages appear frequently
- Intermittent loss of internet access

#### Troubleshooting Steps

**Step 1: Check Network Stability**
```powershell
# Continuous ping to monitor connection
ping -t YOUR_SERVER_IP

# Monitor for packet loss over time
```

**Step 2: Review Windows Event Logs**
```powershell
# Check VPN-related events
Get-WinEvent -LogName "Application" | Where-Object {$_.ProviderName -like "*VPN*" -or $_.ProviderName -like "*RAS*"} | Select-Object -First 10 TimeCreated, Id, LevelDisplayName, Message

# Check system events
Get-WinEvent -LogName "System" | Where-Object {$_.Id -eq 20227 -or $_.Id -eq 20225} | Select-Object -First 5
```

**Step 3: Adjust Power Management**
```powershell
# Disable power management for network adapters
Get-NetAdapter | ForEach-Object {
    $adapter = Get-WmiObject -Class Win32_NetworkAdapter | Where-Object {$_.NetConnectionID -eq $_.Name}
    if ($adapter) {
        $adapter.SetPowerManagement($false)
    }
}
```

**Step 4: Check for Software Conflicts**
- Temporarily disable antivirus software
- Close other VPN software
- Check for network management software conflicts

## Certificate Issues

### Issue: Certificate Installation Fails

#### Symptoms
- "Access denied" when installing certificates
- Certificates not appearing in Windows Certificate Store
- Authentication failures

#### Troubleshooting Steps

**Step 1: Run as Administrator**
```powershell
# Ensure PowerShell is running as Administrator
# Right-click PowerShell → "Run as Administrator"

# Verify admin privileges
([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole] "Administrator")
```

**Step 2: Manual Certificate Installation**
```powershell
# Install CA certificate manually
certlm.msc
# Navigate to Trusted Root Certification Authorities > Certificates
# Right-click > All Tasks > Import > Browse to ca.crt

# Install client certificate manually
# Navigate to Personal > Certificates  
# Right-click > All Tasks > Import > Browse to client.p12
```

**Step 3: Check Certificate Permissions**
```powershell
# Check file permissions
Get-Acl "path\to\client-certs\ca.crt" | Format-List

# Fix permissions if needed
icacls "path\to\client-certs\*" /grant Users:R
```

### Issue: Certificate Expired

#### Symptoms
- Previously working connection now fails
- Certificate validity errors in logs
- Authentication rejected by server

#### Solution
1. **Check certificate expiration:**
   ```powershell
   .\target\release\tvpn-client.exe list-certs --show-expiry
   ```

2. **Generate new certificates on server:**
   ```bash
   # On the server
   sudo /usr/local/bin/tvpn-server generate-client-cert --name "renewed-client"
   ```

3. **Install new certificates:**
   ```powershell
   # Remove old certificates
   .\target\release\tvpn-client.exe remove-certs
   
   # Install new certificates
   .\target\release\tvpn-client.exe install-certs --cert-bundle new-client-certs
   ```

## Performance Issues

### Issue: Slow VPN Speeds

#### Symptoms
- Significantly reduced internet speed when VPN is connected
- High latency or timeouts
- Poor streaming or download performance

#### Troubleshooting Steps

**Step 1: Baseline Speed Test**
```powershell
# Test speed without VPN
.\target\release\tvpn-client.exe disconnect
# Run speed test at speedtest.net or fast.com

# Test speed with VPN
.\target\release\tvpn-client.exe connect
# Run speed test again and compare
```

**Step 2: Check Server Performance**
```bash
# On the server, check resource usage
htop
iotop
nethogs
```

**Step 3: Optimize MTU Settings**
```powershell
# Find optimal MTU size
ping -f -l 1472 YOUR_SERVER_IP  # Start with 1472, reduce if fragmentation occurs

# Set MTU for VPN adapter (example: 1436)
netsh interface ipv4 set subinterface "TVPN" mtu=1436 store=persistent
```

**Step 4: DNS Optimization**
```powershell
# Try different DNS servers
.\target\release\tvpn-client.exe configure-dns --servers "1.1.1.1,1.0.0.1"
# Or
.\target\release\tvpn-client.exe configure-dns --servers "8.8.8.8,8.8.4.4"
```

### Issue: High CPU Usage

#### Symptoms
- System becomes slow when VPN is connected
- High CPU usage in Task Manager
- System fan running constantly

#### Troubleshooting Steps

**Step 1: Identify Resource-Heavy Processes**
```powershell
# Check processes using high CPU
Get-Process | Sort-Object CPU -Descending | Select-Object -First 10 Name, CPU, WorkingSet

# Monitor network-related processes
Get-Process | Where-Object {$_.Name -like "*vpn*" -or $_.Name -like "*ipsec*"} | Select-Object Name, CPU, WorkingSet
```

**Step 2: Adjust Encryption Settings**
- Consider using AES-128 instead of AES-256 for better performance
- Check if hardware acceleration is available

**Step 3: Update Network Drivers**
```powershell
# Check driver versions
Get-NetAdapter | Select-Object Name, DriverVersion, DriverDate, DriverProvider
```

## Server-Side Issues

### Issue: Server Unreachable

#### Symptoms
- Cannot ping server IP
- Connection timeouts
- "Server not responding" errors

#### Troubleshooting Steps

**Step 1: Verify Server Status**
```bash
# On the server
systemctl status tvpn-server strongswan

# Check if services are listening
netstat -ulnp | grep :500
netstat -ulnp | grep :4500
```

**Step 2: Check Server Firewall**
```bash
# Check firewall status
ufw status  # Ubuntu/Debian
firewall-cmd --list-all  # CentOS/RHEL

# Check iptables rules
iptables -L
iptables -t nat -L
```

**Step 3: Verify Network Configuration**
```bash
# Check IP forwarding
cat /proc/sys/net/ipv4/ip_forward  # Should be 1

# Check routes
ip route show

# Test external connectivity from server
ping 8.8.8.8
```

### Issue: Server Certificate Problems

#### Symptoms
- Certificate validation failures
- "Untrusted certificate" errors
- Authentication rejected

#### Solution
```bash
# On the server, regenerate certificates
sudo ./scripts/generate-certs.sh --force

# Restart services
sudo systemctl restart strongswan tvpn-server

# Copy new certificates to client
scp /etc/tvpn/certs/client-certs.tar.gz user@client-machine:
```

## Windows-Specific Issues

### Issue: Windows Updates Break VPN

#### Symptoms
- VPN worked before Windows update
- "Error 809" or similar after update
- Network adapter missing

#### Solution
```powershell
# Re-register VPN components
regsvr32 rasapi32.dll
regsvr32 rasman.dll
regsvr32 rasdlg.dll

# Reset network stack
netsh winsock reset
netsh int ip reset

# Restart networking services
Restart-Service RasMan
Restart-Service PolicyAgent

# Reboot system
Restart-Computer
```

### Issue: Windows Firewall Blocking VPN

#### Symptoms
- Connection works with firewall disabled
- Specific error codes related to firewall
- Inconsistent connectivity

#### Solution
```powershell
# Add firewall rules for VPN
New-NetFirewallRule -DisplayName "TVPN IKE" -Direction Inbound -Protocol UDP -LocalPort 500
New-NetFirewallRule -DisplayName "TVPN IKE-NAT" -Direction Inbound -Protocol UDP -LocalPort 4500
New-NetFirewallRule -DisplayName "TVPN ESP" -Direction Inbound -Protocol 50

# Allow VPN traffic
New-NetFirewallRule -DisplayName "TVPN Allow" -Direction Outbound -Action Allow -RemoteAddress YOUR_SERVER_IP
```

## Network Environment Issues

### Issue: Corporate Firewall Blocking VPN

#### Symptoms
- VPN works from home but not from office
- Specific ports blocked
- Deep packet inspection interference

#### Solutions

**Option 1: Use Different Ports**
```bash
# On server, configure strongSwan to use different ports
# Edit /etc/strongswan/ipsec.conf
# Add: conn %default
#      ikeport=4500
#      nattport=4501
```

**Option 2: Try TCP Mode**
- Some firewalls allow TCP but block UDP
- Consider using TCP-based VPN protocols as alternative

**Option 3: Use Port 443 (HTTPS)**
```bash
# Configure server to use port 443
# Most corporate firewalls allow HTTPS traffic
```

### Issue: ISP Throttling or Blocking VPN

#### Symptoms
- Extremely slow speeds on specific ISPs
- Connection drops frequently
- VPN works on mobile hotspot but not home internet

#### Solutions

**Option 1: Obfuscation**
- Use port 443 to mimic HTTPS traffic
- Consider traffic obfuscation techniques

**Option 2: Different Protocols**
- Try L2TP/IPsec instead of IKEv2
- Consider OpenVPN as alternative

**Option 3: Server Location**
- Use server in different geographic location
- Consider multiple servers for redundancy

## Advanced Troubleshooting

### Packet Capture Analysis

```powershell
# Capture VPN traffic for analysis
netsh trace start capture=yes tracefile=vpn-trace.etl provider=Microsoft-Windows-VPN

# Reproduce the issue

# Stop capture
netsh trace stop

# Convert to text for analysis
netsh trace convert vpn-trace.etl
```

### Registry Debugging

**Important:** Only modify registry if you understand the risks.

```powershell
# Enable VPN logging in registry
Set-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Services\RasMan\Parameters" -Name "LoggingFlags" -Value 0xFFFFFFFF

# Restart RAS service
Restart-Service RasMan

# Check logs in Event Viewer after reproducing issue
```

### Log Analysis

```powershell
# Comprehensive log collection
mkdir C:\TVPN\Logs
Get-WinEvent -LogName "Application" | Where-Object {$_.ProviderName -like "*VPN*"} | Export-Csv C:\TVPN\Logs\vpn-app-logs.csv
Get-WinEvent -LogName "System" | Where-Object {$_.Id -in @(20227,20225,7000,7001)} | Export-Csv C:\TVPN\Logs\vpn-system-logs.csv
ipconfig /all > C:\TVPN\Logs\network-config.txt
route print > C:\TVPN\Logs\routing-table.txt
```

## Getting Additional Help

### Information to Collect Before Seeking Help

1. **Diagnostic Report:**
   ```powershell
   .\target\release\tvpn-client.exe diagnose --output "diagnostic-report.txt"
   ```

2. **System Information:**
   ```powershell
   systeminfo > system-info.txt
   Get-NetAdapter > network-adapters.txt
   Get-NetIPConfiguration > ip-config.txt
   ```

3. **Error Messages:**
   - Exact error messages and codes
   - Screenshots of error dialogs
   - Event log entries with timestamps

4. **Environment Details:**
   - Windows version and build
   - Network environment (home, office, public)
   - ISP and connection type
   - Antivirus and security software
   - Recent system changes

### Contact Information

Since this is a personal project, consider:
1. Reviewing all documentation thoroughly
2. Checking online forums for similar issues
3. Consulting with network administrators if in corporate environment
4. Considering alternative VPN solutions if issues persist

## Prevention and Maintenance

### Regular Health Checks

Create a weekly maintenance script:

```powershell
# weekly-maintenance.ps1
Write-Host "=== TVPN Weekly Maintenance ==="

# Check certificate expiration
.\target\release\tvpn-client.exe list-certs --show-expiry

# Test connectivity
$ping = Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 500
if ($ping.TcpTestSucceeded) {
    Write-Host "Server connectivity: OK"
} else {
    Write-Host "Server connectivity: FAILED"
}

# Check for Windows updates
Get-WindowsUpdate

# Clean old log files
Get-ChildItem "C:\TVPN\Logs" -Filter "*.log" | Where-Object {$_.LastWriteTime -lt (Get-Date).AddDays(-30)} | Remove-Item

Write-Host "Maintenance complete"
```

### Best Practices

1. **Regular Updates:** Keep TVPN client and Windows updated
2. **Certificate Management:** Set calendar reminders for certificate expiration
3. **Backup Configuration:** Save VPN configuration and certificates securely
4. **Monitor Performance:** Track connection speed and stability over time
5. **Security Audit:** Regularly review logs for unusual activity

This troubleshooting guide should help resolve most common TVPN issues. For persistent problems, consider the specific networking environment and consult relevant system administrators.
