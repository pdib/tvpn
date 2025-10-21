# TVPN BPF Filter Debugging Guide

## Current Issue
The BPF filter on the server-side is not capturing any traffic despite having:
- IP routes configured
- iptables/MASQUERADE set up  
- IP forwarding enabled

## Enhanced Debugging Features Added

The server now includes comprehensive debugging output:

1. **Device Listing**: Shows all available network interfaces with their status
2. **Packet Capture Logging**: Logs every captured packet with source/destination
3. **Timeout Monitoring**: Reports when no packets are captured for 30 seconds
4. **Client Route Tracking**: Shows when clients are registered/unregistered
5. **BPF Filter Updates**: Shows the exact filter being applied

## Step-by-Step Debugging Process

### 1. Start the Enhanced Server
```bash
cargo run --bin tvpn-server
```

Look for these log messages:
- `📡 Available network devices:` - Lists all interfaces
- `🔍 Starting return traffic capture on: <interface>`
- `🐛 Debug mode: Starting with wide filter`
- `🔧 Initial BPF filter: ip (captures all IPv4 traffic for debugging)`

### 2. Verify Network Configuration

**Check routing:**
```bash
ip route show | grep 192.168.1
# Should show: 192.168.1.0/24 dev lo scope link
```

**Check NAT rules:**
```bash
iptables -t nat -L POSTROUTING -n
# Should show MASQUERADE rule for 192.168.1.0/24
```

**Check IP forwarding:**
```bash
cat /proc/sys/net/ipv4/ip_forward
# Should output: 1
```

### 3. Test Basic Connectivity

**Test internet access:**
```bash
ping -c 2 8.8.8.8
```

**Test client IP routing:**
```bash
ping -c 1 192.168.1.100
# This might timeout, but routing should be configured
```

### 4. Manual Traffic Testing

**ISSUE IDENTIFIED**: Source IP spoofing with `hping3 -a` doesn't work on many systems due to security restrictions. The packet shows the actual interface IP (10.0.0.4) instead of the spoofed IP (192.168.1.100).

**Better approach - Test with proper routing:**

First, add the client IP to loopback to make it locally routable:
```bash
# Add client IP to loopback interface
sudo ip addr add 192.168.1.100/32 dev lo

# Verify it's added
ip addr show lo
```

Then test traffic generation:
```bash
# In terminal 1 - Monitor return traffic:
sudo tcpdump -i any -n "dst host 192.168.1.100"

# In terminal 2 - Generate outbound traffic FROM the client IP:
# Use netcat to make a real connection from the client IP
sudo ip netns exec default bash -c "
  # Bind to the client IP and make a connection
  curl --interface 192.168.1.100 --connect-timeout 5 http://8.8.8.8:80/ || true
"
```

**Alternative using raw sockets (if available):**
```bash
# Create a raw socket connection that properly routes
python3 -c "
import socket
import time
s = socket.socket(socket.AF_INET, socket.SOCK_RAW, socket.IPPROTO_TCP)
s.bind(('192.168.1.100', 0))
# This will generate proper outbound traffic with correct source IP
"
```

**Expected results:**
- Outgoing: 192.168.1.100 → 8.8.8.8 (now with correct source)
- Return: 8.8.8.8 → 192.168.1.100 (should appear if NAT/routing works)

**Simpler test - Direct packet injection:**
If the above doesn't work, test the BPF filter directly:
```bash
# In terminal 1 - Monitor for ANY traffic to client subnet:
sudo tcpdump -i any -n "dst net 192.168.1.0/24"

# In terminal 2 - Inject a packet directly to the client IP:
sudo ip route get 192.168.1.100  # Should show route via lo
ping -c 1 192.168.1.100           # This should generate return traffic
```

The key insight: Your system's real IP is 10.0.0.4, so return traffic from external servers will naturally go there, not to 192.168.1.100 unless you have proper NAT rules that rewrite the destination.

### 5. Connection Tracking Verification

```bash
# Monitor connection tracking:
cat /proc/net/nf_conntrack | grep 192.168

# Real-time monitoring:
watch "cat /proc/net/nf_conntrack | grep 192.168"
```

### 6. Expected Server Output

When everything is working, you should see:
```
📡 Available network devices:
  - eth0 (Ethernet) [UP, RUNNING]
  - lo (Loopback) [UP, RUNNING, LOOPBACK]
🔍 Starting return traffic capture on: eth0
🐛 Debug mode: Starting with wide filter to see available traffic
🔧 Initial BPF filter: ip (captures all IPv4 traffic for debugging)
✅ Return traffic capture ready on interface: eth0
```

When a client connects:
```
📝 Registered client route: 192.168.1.100 -> 127.0.0.1:8080
🔄 Updating BPF filter for clients: [192.168.1.100]
```

When return traffic is captured:
```
🔍 Captured packet: 8.8.8.8 → 192.168.1.100 (TCP)
✅ Found route for 192.168.1.100 -> 127.0.0.1:8080
```

### 7. Common Issues and Solutions

**No packets captured at all:**
- Verify BPF filter isn't too restrictive
- Check if interface is correct (try `any` interface)
- Ensure running as root/with proper privileges

**Packets captured but no client routes:**
- Client hasn't connected yet
- Client registration not working
- Check client-side connection

**Return traffic not reaching client IP:**
- NAT rule not working
- IP forwarding disabled
- Firewall blocking traffic
- Route to client subnet missing

**Connection tracking empty:**
- No outbound connections from client subnet
- Conntrack module not loaded
- Firewall dropping packets before tracking

### 8. Quick Setup Commands

If you need to reconfigure networking:
```bash
# Enable IP forwarding
echo 1 > /proc/sys/net/ipv4/ip_forward

# Add route for client subnet
ip route add 192.168.1.0/24 dev lo

# Add NAT rule
iptables -t nat -A POSTROUTING -s 192.168.1.0/24 -j MASQUERADE

# Verify configuration
ip route show | grep 192.168
iptables -t nat -L POSTROUTING -n
```

### 9. Alternative Testing Without Client

If you want to test the capture mechanism without a full client:
```bash
# Simulate return traffic directly:
sudo hping3 -I lo -a 8.8.8.8 -p 12345 192.168.1.100
```

This should trigger the BPF filter and appear in server logs.

## Next Steps

Once BPF filter is capturing traffic correctly:
1. Verify client route lookup works
2. Test actual packet forwarding to client
3. Implement Step 4: Encryption/tunneling layer

The current architecture is correct - we just need to resolve why the BPF filter isn't seeing the expected return traffic.
