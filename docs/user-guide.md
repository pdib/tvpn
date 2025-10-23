# TVPN User Guide

Daily usage guide for TVPN educational VPN.

## Quick Start

### Starting the Client

**IMPORTANT:** Must run as Administrator!

```powershell
# Navigate to TVPN directory
cd C:\path\to\tvpn

# Start client (replace with your server IP)
.\target\release\tvpn-client.exe --server=YOUR_SERVER_IP:8080
```

### What Happens

When the client starts:
1. Checks for admin privileges (exits if not admin)
2. Initializes encryption with pre-shared key
3. Creates UDP tunnel to server
4. Starts WinDivert packet capture
5. Begins tunneling traffic matching the filter

### Currently Captured Traffic

By default, only traffic to these destinations is captured:
- `8.8.8.8` (Google DNS)
- `34.117.59.81` (Example destination)

**All other traffic uses your normal internet connection.**

## Testing Your Connection

### Test 1: Ping Google DNS
```powershell
ping 8.8.8.8
```

**Expected output:**
- Client shows: "Packet #1", "Encrypted successfully", "Injected: ..."
- Server logs show: "Packet #1 from CLIENT_IP"
- Ping replies received

### Test 2: Verify Traffic Flow

Watch the client output:
```
Packet #1: 84 bytes
  🚀 TUNNEL THIS: 192.168.1.100 -> 8.8.8.8 (ICMP)
  ✅ Encrypted successfully!
  🌐 Packet sent to VPN server successfully!
🔙 Return packet #1: 112 bytes
  ✅ Return packet decrypted: 84 bytes
  🚀 INJECTED: 8.8.8.8 -> 192.168.1.100 (ICMP) - 84 bytes
```

## Stopping the Client

Press `Ctrl+C` in the PowerShell window, or simply close the window.

Traffic will immediately revert to normal routing.

## Understanding the Output

### Client Messages

**Outbound traffic:**
```
Packet #1: 84 bytes
  🚀 TUNNEL THIS: [src] -> [dst] (protocol)
  ✅ Encrypted successfully!
  🌐 Packet sent to VPN server successfully!
```

**Return traffic:**
```
🔙 Return packet #1: 112 bytes
  ✅ Return packet decrypted: 84 bytes
  🚀 INJECTED: [src] -> [dst] (protocol) - 84 bytes
```

### Server Messages

**Receiving client traffic:**
```
📦 Packet #1 from CLIENT_IP:PORT: 112 bytes
  📄 IP packet: [hex data]
  ✅ Raw packet injected: 84 bytes sent
     Route: CLIENT_IP -> DEST_IP
```

**Sending return traffic:**
```
🔙 Return packet sent to CLIENT_IP:PORT: 112 bytes
```

## Advanced Usage

### Changing the Traffic Filter

To capture different traffic, modify `src/client/main.rs`:

```rust
// Current filter (line ~83)
let filter = format!("outbound && !loopback && (ip && (ip.DstAddr == 8.8.8.8 || ip.DstAddr == 34.117.59.81))");

// Examples of other filters:

// Capture all DNS traffic
"outbound && udp.DstPort == 53"

// Capture all web traffic
"outbound && (tcp.DstPort == 80 || tcp.DstPort == 443)"

// Capture all traffic to a specific subnet
"outbound && ip.DstAddr >= 10.0.0.0 && ip.DstAddr <= 10.255.255.255"
```

After changing, rebuild the client:
```powershell
cargo build --release --bin tvpn-client
```

### Listing Network Interfaces

```powershell
.\target\release\tvpn-client.exe --list-interfaces
```

This shows all network interfaces pcap can see (for reference).

## Common Issues

### "Administrative privileges required"
**Solution:** Run PowerShell as Administrator

### No packets being captured
**Cause:** Your traffic doesn't match the filter  
**Solution:** 
- Test with `ping 8.8.8.8` (should be captured)
- Check the filter in source code
- Verify WinDivert is working

### Can't connect to server
**Check:**
1. Server is running: `ssh SERVER_IP "systemctl status tvpn-server"`
2. Firewall allows UDP 8080: `ssh SERVER_IP "ufw status"`
3. Network connectivity: `Test-NetConnection -ComputerName SERVER_IP -Port 8080`

### Packets captured but no responses
**Check server logs:**
```bash
ssh SERVER_IP "journalctl -u tvpn-server -f"
```

Look for decryption errors or forwarding failures.

## Learning Opportunities

### Watch Packet Flow

Run with verbose output and watch:
1. Packet capture (WinDivert intercepts outbound traffic)
2. Encryption (AES-256-GCM with random nonce)
3. UDP transmission (encapsulated packet sent to server)
4. Decryption on server
5. Raw socket injection on server
6. Return traffic capture
7. Return encryption
8. Return decryption on client
9. Packet injection back into Windows

### Experiment Safely

Try:
- Different filters to tunnel different traffic
- Monitoring with Wireshark (see encrypted UDP packets)
- Testing latency impact
- Analyzing encryption overhead
- Understanding NAT behavior on server

## Security Reminders

⚠️ **This is educational software:**
- Pre-shared key is hardcoded
- No protection against MITM attacks
- Limited traffic tunneling
- Single-user design

**Do not rely on this for privacy or security.**

## Getting Help

If you encounter issues:
1. Check this guide
2. Review [Troubleshooting](troubleshooting.md)
3. Check server logs with `journalctl -u tvpn-server`
4. Review client output for error messages

## Tips

- **Start simple:** Begin by tunneling ping to 8.8.8.8
- **Read the output:** Client is verbose to show you what's happening
- **Monitor both sides:** Watch client and server logs together
- **Experiment:** Change filters, destinations, etc.
- **Learn:** This is a teaching tool - explore the code!
