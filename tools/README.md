# TVPN Diagnostic and Testing Tools

This directory contains helpful scripts for testing, debugging, and monitoring your TVPN server's return traffic functionality.

## 📁 Files

### `test_return_traffic.sh`
**Purpose**: Comprehensive test suite that verifies your server's network configuration and return traffic capability.

**What it does**:
- ✅ Checks IP forwarding is enabled
- ✅ Verifies routing table has client subnet route
- ✅ Confirms NAT/MASQUERADE rules are configured
- ✅ Assigns client IP to loopback for testing
- ✅ Tests actual return traffic capture
- ✅ Inspects connection tracking state

**Usage**:
```bash
sudo bash tools/test_return_traffic.sh
```

**When to use**: 
- First time setting up the server
- After changing network configuration
- When troubleshooting "no return traffic" issues

---

### `monitor_traffic.sh`
**Purpose**: Real-time monitoring of VPN traffic and client connections.

**What it shows**:
- Active connection count
- List of connected client IPs
- Live capture of return traffic packets
- Updates every 10 seconds

**Usage**:
```bash
sudo bash tools/monitor_traffic.sh
```

**When to use**:
- While server is running
- To verify clients are connecting
- To see return traffic in real-time
- For debugging connection issues

---

### `diagnose_return_traffic.md`
**Purpose**: Complete reference guide for understanding and debugging return traffic.

**What it contains**:
- Visual flow diagram of packet journey
- Code references for key components
- Common issues and solutions
- Testing procedures
- Expected log output examples

**Usage**: Read it! It's documentation.

**When to use**:
- To understand how return traffic works
- When debugging issues
- When modifying the return traffic code

---

## 🚀 Quick Start Guide

### 1. First-Time Setup
```bash
# Run the test suite to configure networking
sudo bash tools/test_return_traffic.sh
```

This will automatically:
- Enable IP forwarding
- Add routes for client subnet
- Configure NAT rules
- Test the configuration

### 2. Start Your Server
```bash
# In one terminal
cargo run --release --bin tvpn-server
```

You should see:
```
✓ Server listening on 0.0.0.0:8080
🔍 Starting return traffic capture on: eth0
🔄 Return traffic handler started
```

### 3. Monitor Traffic (Optional)
```bash
# In another terminal
sudo bash tools/monitor_traffic.sh
```

This shows live traffic statistics and helps verify everything is working.

### 4. Connect a Client
Start your TVPN client and send some traffic. You should see:

**On server**:
```
📦 Packet #1 from 192.168.1.100:12345
  ✅ Decryption successful!
  📝 Client registered for return traffic: 192.168.1.100 → 192.168.1.100:12345
  🎉 Outbound packet forwarded successfully!
```

And when return traffic arrives:
```
✅ Found matching client route: 192.168.1.100 → 192.168.1.100:12345
🔙 Return packet sent to 192.168.1.100:12345: 156 bytes
```

---

## 🔧 Troubleshooting

### Problem: No return traffic captured

**Check**:
```bash
# Is traffic actually arriving?
sudo tcpdump -i any -n 'dst host 192.168.1.100'

# Is NAT working?
cat /proc/net/nf_conntrack | grep 192.168.1

# Is IP forwarding enabled?
cat /proc/sys/net/ipv4/ip_forward  # Should output: 1
```

**Solution**: Run `tools/test_return_traffic.sh` to fix configuration

---

### Problem: BPF filter not capturing

**Check**:
- Is the server selecting the correct network interface?
- Are you running as root?
- Is tcpdump showing packets but pcap isn't?

**Solution**: Check `docs/debugging-current-issue.md` for detailed BPF troubleshooting

---

### Problem: Client registered but no return packets

**Check**:
```bash
# Monitor for return traffic
sudo tcpdump -i any -n 'dst host 192.168.1.100' -v

# Check if outbound packet was sent
# (Look for packets FROM 192.168.1.100)
sudo tcpdump -i any -n 'src host 192.168.1.100' -v
```

**Possible causes**:
- Internet destination not responding
- Firewall blocking return traffic
- Connection tracking not working
- Route to client IP missing

---

## 📚 Additional Resources

- **Main Docs**: See `docs/` directory for architecture and protocol documentation
- **Server Code**: `src/server/` contains the implementation
  - `main.rs` - Entry point and return traffic handler
  - `capture.rs` - BPF packet capture logic
  - `forwarding.rs` - Outbound packet injection
- **Client Code**: `src/client/` for the client implementation

---

## 🎯 Understanding the Flow

```
CLIENT → [Encrypt] → SERVER → [Decrypt] → INTERNET
                       ↓
                  Register Client
                       ↓
INTERNET → Linux NAT → [Capture] → [Encrypt] → CLIENT
```

The key insight: **Linux connection tracking handles NAT translation automatically!**

When you inject a packet with source IP `192.168.1.100`:
1. Linux NAT translates it to server's public IP for outbound
2. Linux remembers the connection in conntrack
3. Return traffic gets automatically translated back to `192.168.1.100`
4. Your BPF filter captures it
5. You encrypt and send back to client

---

## 🧪 Testing Tips

### Test without a full client:
```bash
# 1. Setup networking
sudo bash tools/test_return_traffic.sh

# 2. Start server
cargo run --release --bin tvpn-server

# 3. In another terminal, generate test traffic
ping -I 192.168.1.100 -c 1 8.8.8.8

# 4. Monitor return traffic
sudo tcpdump -i any -n 'dst host 192.168.1.100'
```

### Manual packet injection test:
```bash
# Send raw IP packet using scapy or hping3
sudo hping3 -I lo -a 8.8.8.8 192.168.1.100

# This should trigger the BPF filter
```

---

## 🤝 Contributing

If you create new diagnostic tools or improve existing ones, please:
1. Add documentation here
2. Include usage examples
3. Explain when to use the tool
4. Add error handling and helpful output messages

---

## 📝 Notes

- All scripts require root/sudo privileges (for network operations)
- Scripts are designed for Linux servers
- Client IP subnet defaults to `192.168.1.0/24` (configurable in scripts)
- Default test destination is `8.8.8.8` (Google DNS)

---

**Need help?** Check `diagnose_return_traffic.md` for detailed explanations and troubleshooting steps!
