# Client-Side Packet Interception Setup

## Problem
The VPN client is capturing packets and sending them through the tunnel, but the original packets are STILL being sent directly to destinations. This means:
- Destinations receive packets twice (direct + tunneled)
- VPN isn't actually routing traffic, just duplicating it

## Solution: Block Original Packets

### Option 1: iptables Rules (Linux)
```bash
# Block outbound traffic that should go through VPN
# Replace with your actual client IP and target networks
iptables -A OUTPUT -s 192.168.1.100 -d 8.8.8.8 -j DROP

# Or block all traffic from VPN client IP except to VPN server
iptables -A OUTPUT -s 192.168.1.100 ! -d VPN_SERVER_IP -j DROP

# To remove rules later:
iptables -D OUTPUT -s 192.168.1.100 -d 8.8.8.8 -j DROP
```

### Option 2: Routing Table Manipulation
```bash
# Route traffic to a null interface or through VPN interface
ip route add 8.8.8.8 via [VPN_GATEWAY] dev [VPN_INTERFACE]
```

### Option 3: Raw Socket with SO_DONTROUTE (Code Solution)
Modify the capture to use raw sockets that don't trigger normal routing.

## Implementation in Code

We need to add packet dropping/blocking after capture. The cleanest approach is to:

1. **Capture outbound packets** (current implementation ✅)
2. **Immediately drop them** with iptables or routing rules
3. **Send only through tunnel** 

## Testing the Fix

Before applying the fix:
```bash
# Test direct connectivity
ping 8.8.8.8
# Should work normally

# Start VPN client (current behavior)
# ping should still work because packets go both ways
```

After applying the fix:
```bash
# Start VPN client
# Apply blocking rules

# Test connectivity
ping 8.8.8.8
# Should ONLY work through VPN tunnel, not direct
```

## Temporary Manual Test

To verify this is the issue:
```bash
# Manually block direct traffic
sudo iptables -A OUTPUT -s YOUR_CLIENT_IP -d 8.8.8.8 -j DROP

# Now run client and test
# Traffic should only go through VPN
```

If this fixes the "double traffic" issue, then we know packet interception is the solution needed.
