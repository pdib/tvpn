# TVPN IP Address Flow Documentation

## Overview
Understanding the different IP addresses and sockets used in the VPN forwarding/return process.

## Key Concept: VPN Server as a NAT Gateway
The VPN server acts like a **NAT (Network Address Translation) gateway**:
- It does NOT rewrite the source IP in outbound packets
- It captures return traffic based on destination IP
- It maintains a mapping table for routing return traffic back to clients

## IP Address Types and Flow

### 1. Client Real IP Address
```
Example: 192.168.1.100 (client's actual network IP)
```
- **Where**: Inside the IP packet header (source IP field)
- **Purpose**: The client's real IP on their local network
- **Flow**: Client → VPN Server → Internet (unchanged)
- **Usage**: Used as destination for return traffic

### 2. VPN Server IP Address  
```
Example: 4.190.168.64 (server's public IP)
```
- **Where**: Server's network interface
- **Purpose**: Where the server receives encrypted UDP packets
- **Flow**: Outbound packets appear to come from this IP to the internet
- **Usage**: Internet sees this as the source of all VPN traffic

### 3. Client Tunnel Address
```
Example: 192.168.1.100:12345 (client's UDP socket)
```
- **Where**: UDP socket address from encrypted tunnel
- **Purpose**: Where to send encrypted return packets back to client
- **Flow**: Server → Client (encrypted tunnel)
- **Usage**: Return traffic routing

### 4. Destination IP Address
```
Example: 8.8.8.8 (Google DNS)
```
- **Where**: IP packet header (destination IP field) 
- **Purpose**: Final destination on the internet
- **Flow**: Unchanged through the VPN tunnel
- **Usage**: Where the packet ultimately goes

## Packet Flow Example

### Outbound Packet Flow (Client → Internet)
```
1. Client Machine (192.168.1.100)
   └─ Creates packet: 192.168.1.100 → 8.8.8.8
   └─ Encrypts packet
   └─ Sends via UDP: 192.168.1.100:12345 → 4.190.168.64:8080

2. VPN Server (4.190.168.64)
   └─ Receives encrypted UDP from: 192.168.1.100:12345  
   └─ Decrypts packet: 192.168.1.100 → 8.8.8.8
   └─ Registers client: 192.168.1.100 → 192.168.1.100:12345
   └─ Injects packet into Linux network stack
   └─ Linux NAT rewrites and routes: 4.190.168.64 → 8.8.8.8

3. Internet sees: 4.190.168.64 → 8.8.8.8
```

### Return Packet Flow (Internet → Client) - THE KEY INSIGHT
```
1. Internet Response
   └─ Packet arrives: 8.8.8.8 → 4.190.168.64 (to server's IP)
   └─ Linux NAT reverses the translation
   └─ Linux delivers: 8.8.8.8 → 192.168.1.100 (back to original client IP)

2. VPN Server Return Capture
   └─ BPF filter captures: dst host 192.168.1.100
   └─ Looks up client route: 192.168.1.100 → 192.168.1.100:12345
   └─ Encrypts packet: 8.8.8.8 → 192.168.1.100  
   └─ Sends via UDP: 4.190.168.64:8080 → 192.168.1.100:12345

3. Client receives encrypted packet
   └─ Decrypts: 8.8.8.8 → 192.168.1.100
   └─ Injects into local network stack
```

## Linux NAT Connection Tracking

### How Linux NAT Works
Linux maintains a **connection tracking table** (conntrack) that remembers:
```
Outbound: 192.168.1.100:12345 → 8.8.8.8:53 
Rewritten: 4.190.168.64:54321 → 8.8.8.8:53
```

When return traffic arrives:
```
1. Receives: 8.8.8.8:53 → 4.190.168.64:54321
2. Conntrack lookup: "This belongs to 192.168.1.100:12345"  
3. Rewrites back: 8.8.8.8:53 → 192.168.1.100:12345
4. Delivers to local stack as: 8.8.8.8 → 192.168.1.100
```

### Why Our BPF Filter Works
The Linux NAT system **automatically reverses the translation** for return traffic:
- Internet sends: `8.8.8.8 → 4.190.168.64`
- Linux NAT converts back to: `8.8.8.8 → 192.168.1.100`  
- Our BPF filter sees: `dst host 192.168.1.100` ✅

## Why We Don't Rewrite Source IP

### Traditional Approach (what you might expect):
```
❌ Rewrite source IP: 192.168.1.100 → 4.190.168.64
❌ Problem: Return traffic goes to 4.190.168.64, not 192.168.1.100
❌ Can't capture return traffic with BPF filter
```

### Our Approach (NAT-like):
```
✅ Keep source IP: 192.168.1.100 (unchanged)
✅ Linux NAT handles outbound translation automatically  
✅ Return traffic destined for 192.168.1.100 can be captured
✅ BPF filter: "dst host 192.168.1.100" works perfectly
```

## Network Configuration Requirements

### Server Network Setup - CRITICAL
For the return traffic flow to work, the VPN server must be configured so that:

1. **Client IP subnets are routed to the server**
   ```bash
   # Tell Linux that client IPs (192.168.x.x) are "local"
   ip route add 192.168.0.0/16 dev lo
   ```

2. **NAT is enabled for outbound traffic**
   ```bash
   # Enable IP forwarding
   sysctl net.ipv4.ip_forward=1
   
   # Verify with
   cat /proc/sys/net/ipv4/ip_forward
   
   # NAT outbound traffic from client subnets
   iptables -t nat -A POSTROUTING -s 192.168.0.0/16 -j MASQUERADE
   ```

3. **Connection tracking is enabled** (usually default)
   ```bash
   # Verify conntrack module is loaded
   lsmod | grep nf_conntrack
   ```

### Why This Configuration Works

#### Without Proper Routing:
```
❌ Internet responds: 8.8.8.8 → 4.190.168.64
❌ Linux: "192.168.1.100 is not local, drop packet"
❌ Our BPF filter never sees the packet
```

#### With Proper Routing:
```
✅ Internet responds: 8.8.8.8 → 4.190.168.64  
✅ Linux NAT: "This belongs to 192.168.1.100" (conntrack lookup)
✅ Linux delivers: 8.8.8.8 → 192.168.1.100 (to local stack)
✅ Our BPF filter captures: dst host 192.168.1.100
```

### Alternative Approach: TUN Interface
Instead of routing to `lo`, we could use a TUN interface:
```bash
# Create TUN interface for VPN clients
ip tuntap add dev vpn0 mode tun
ip addr add 192.168.0.1/16 dev vpn0
ip link set vpn0 up

# Route client traffic to TUN interface  
ip route add 192.168.0.0/16 dev vpn0
```

This approach:
- ✅ Cleaner separation of VPN traffic
- ✅ Better security isolation
- ✅ Standard VPN server architecture
- ❌ More complex implementation (need to read/write TUN interface)

## Client Route Mapping Table

The server maintains this mapping:
```rust
HashMap<Ipv4Addr, SocketAddr>
// Key: Client's real IP (from packet header)
// Value: Client's tunnel address (UDP socket)

Example entries:
192.168.1.100 → 192.168.1.100:12345
192.168.1.101 → 192.168.1.101:54321  
10.0.0.50     → 10.0.0.50:33333
```

## BPF Filter Logic

### Dynamic Filter Updates
```rust
// No clients: capture nothing
"host 0.0.0.0"  

// One client: capture return traffic for that client
"ip and dst host 192.168.1.100"

// Multiple clients: capture return traffic for all clients  
"ip and (dst host 192.168.1.100 or dst host 192.168.1.101 or dst host 10.0.0.50)"
```

### Why This Works
- Return packets have destination = client's real IP
- BPF filter captures packets destined for any registered client IP
- Server looks up tunnel address and forwards encrypted packet back to client

## Security Considerations

### IP Spoofing Protection
- Server validates that client's tunnel address matches their claimed IP
- Prevents clients from intercepting other clients' traffic
- Each client can only register their own IP address

### Network Isolation  
- Client subnets should be isolated from server's internal network
- Use separate routing tables or network namespaces
- Firewall rules to prevent lateral movement

## Troubleshooting

### Common Issues
1. **Return traffic not captured**: Client IP routes not configured on server
2. **Packets not forwarded**: Server lacks routing for client subnets  
3. **NAT issues**: Linux netfilter/iptables misconfiguration
4. **BPF filter empty**: No clients registered or filter update failed

### Debug Commands
```bash
# Check routing table
ip route show

# Check active BPF filter  
tcpdump -i any -n "dst host 192.168.1.100"

# Check NAT rules
iptables -t nat -L -n
```
