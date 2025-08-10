# TVPN Server BPF Filter Troubleshooting Guide

## ⚠️ CRITICAL PREREQUISITE: Connection Tracking

**Before debugging anything else**, verify connection tracking is available:
```bash
ls -la /proc/net/nf_conntrack
```
If this file doesn't exist, **the VPN cannot work**. See `docs/fix-conntrack.md` for setup instructions.

## Quick Debugging Steps

### 1. Verify Client Registration
Check if clients are being registered when they send packets:
```bash
# Run the server and look for these messages:
📝 Registered client route: 192.168.1.100 → 192.168.1.100:12345
🔧 BPF filter updated: ip and (dst host 192.168.1.100)
```

### 2. Test Basic Connectivity 
From your client machine, test if traffic is flowing:
```bash
# Test DNS (should generate return traffic)
nslookup google.com 8.8.8.8

# Test ping (should generate ICMP return traffic)  
ping -c 1 8.8.8.8

# Test HTTP (should generate TCP return traffic)
curl -I http://httpbin.org/ip
```

### 3. Verify Network Configuration on Server
```bash
# Check if client IP routes are configured
ip route show | grep 192.168

# Should show something like:
# 192.168.0.0/16 dev lo scope link

# Check NAT rules
iptables -t nat -L -n -v | grep 192.168

# Should show MASQUERADE rule for 192.168.0.0/16

# Check IP forwarding
cat /proc/sys/net/ipv4/ip_forward
# Should be 1

# Check connection tracking (CRITICAL!)
cat /proc/net/nf_conntrack | grep 192.168
# Should show active connections for your client IPs
# If file doesn't exist, see docs/fix-conntrack.md - VPN CANNOT work without this!
```

### 4. Test Manual Packet Capture
Test if return traffic is actually arriving at the server:
```bash
# Capture ALL traffic to see if return packets arrive
sudo tcpdump -i any -n host 192.168.1.100

# Capture specifically what our BPF filter should see  
sudo tcpdump -i any -n "dst host 192.168.1.100"

# While running these, generate traffic from client and see if packets appear
```

### 5. Debug Network Interface Selection
Check which interface the server is using for capture:
```bash
# List all interfaces
ip link show

# Check which interface has the default route
ip route show default

# The server should capture on the interface that receives return traffic
```

## Common Issues and Solutions

### Issue 1: Wrong Network Interface
**Problem**: Server capturing on wrong interface
**Solution**: 
```rust
// In capture.rs, explicitly specify interface:
let device = Device::list()?
    .into_iter()  
    .find(|d| d.name == "eth0")  // Replace with your interface
    .ok_or("Interface not found")?;
```

### Issue 2: Client IP Not Routed Correctly
**Problem**: Linux doesn't know where to deliver return traffic
**Test**:
```bash
# Try to ping client IP from server
ping 192.168.1.100
# Should succeed if routing is correct
```
**Solution**:
```bash
# Add route for client subnet
sudo ip route add 192.168.1.0/24 dev lo
```

### Issue 3: NAT Not Working
**Problem**: Outbound packets not being NATted
**Test**:
```bash
# Check conntrack entries
sudo cat /proc/net/nf_conntrack | grep 192.168
```
**Solution**:
```bash
# Enable NAT for client subnet
sudo iptables -t nat -A POSTROUTING -s 192.168.0.0/16 -j MASQUERADE
```

### Issue 4: BPF Filter Syntax Error
**Problem**: Invalid BPF filter expression
**Test**: Check server logs for BPF filter errors
**Solution**: Test filter manually:
```bash
# Test the exact filter the server is using
sudo tcpdump -i any -n "ip and (dst host 192.168.1.100)"
```

### Issue 5: Permissions Issue
**Problem**: Server can't create raw sockets or capture packets
**Solution**:
```bash
# Run server as root
sudo ./target/debug/tvpn-server

# Or grant capabilities
sudo setcap cap_net_raw+ep ./target/debug/tvpn-server
```

## Debugging Commands to Run

### 1. Server-Side Debugging
```bash
# Terminal 1: Run server with verbose output
sudo RUST_LOG=debug ./target/debug/tvpn-server

# Terminal 2: Monitor connection tracking
watch "cat /proc/net/nf_conntrack | grep 192.168"

# Terminal 3: Monitor network traffic  
sudo tcpdump -i any -n "net 192.168.0.0/16"
```

### 2. Client-Side Testing
```bash
# Generate traffic that should create return packets
curl http://httpbin.org/ip    # HTTP request
dig @8.8.8.8 google.com      # DNS query  
ping -c 1 8.8.8.8             # ICMP ping
```

### 3. Verify Packet Flow
```bash
# On server, trace where packets go:
sudo ip route get 192.168.1.100  # Should route to lo or local interface

# Check if return traffic actually arrives:
sudo tcpdump -i any -n -c 10 "dst host 192.168.1.100"
```

## Expected Log Output

When working correctly, you should see:
```
✓ Server listening on 0.0.0.0:8080
📦 Packet #1 from 192.168.1.100:12345: 64 bytes
📝 Registered client route: 192.168.1.100 → 192.168.1.100:12345
🔧 BPF filter updated: ip and (dst host 192.168.1.100)
🔍 Captured return packet: [packet data]
🔙 Return packet sent to 192.168.1.100:12345: 128 bytes
```

## If Still No Traffic

### Minimal Test Setup
1. **Use loopback test**: Configure client IP as 127.0.0.2
2. **Test locally**: `ping 127.0.0.2` from server should generate traffic
3. **Verify BPF**: `sudo tcpdump -i lo dst host 127.0.0.2`

### Alternative Debugging Approach
```rust
// Temporarily capture ALL traffic to see what's available:
capture.filter("ip", true)?;  // Capture all IP traffic
```

### Check Basic Connectivity
```bash
# From server, test if you can reach the internet through the VPN path
# This verifies the outbound NAT is working
curl --interface lo http://httpbin.org/ip
```
