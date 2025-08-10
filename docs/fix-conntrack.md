# Connection Tracking (conntrack) Setup Guide

## Issue: /proc/net/nf_conntrack not found

This means connection tracking is not available, which is **critical** for the VPN to work.
Linux NAT uses connection tracking to automatically reverse address translations for return traffic.

## Check Current Status

### 1. Check if conntrack module is loaded:
```bash
lsmod | grep nf_conntrack
```

### 2. Check if conntrack tools are installed:
```bash
which conntrack
# or
conntrack --version
```

### 3. Check for alternative conntrack files:
```bash
ls -la /proc/net/ | grep conn
# Might be named differently on some systems
```

## Solutions

### Option 1: Load conntrack module
```bash
# Load the connection tracking module
sudo modprobe nf_conntrack

# Load additional modules for IPv4
sudo modprobe nf_conntrack_ipv4

# Check if it worked
ls -la /proc/net/nf_conntrack
```

### Option 2: Install conntrack tools
```bash
# Ubuntu/Debian:
sudo apt-get update
sudo apt-get install conntrack

# CentOS/RHEL:
sudo yum install conntrack-tools
# or
sudo dnf install conntrack-tools

# After installation, try again:
sudo modprobe nf_conntrack
```

### Option 3: Enable in kernel config (if building custom kernel)
Make sure these are enabled:
```
CONFIG_NETFILTER=y
CONFIG_NF_CONNTRACK=m
CONFIG_NF_CONNTRACK_IPV4=m
CONFIG_NF_NAT=m
CONFIG_NF_NAT_IPV4=m
```

## Testing Connection Tracking

### 1. After loading modules, test:
```bash
# Check the file exists
ls -la /proc/net/nf_conntrack

# Generate some traffic to create entries
ping -c 1 8.8.8.8

# Check for entries
cat /proc/net/nf_conntrack | head -5
```

### 2. Test NAT with conntrack:
```bash
# Set up test environment
sudo ip route add 192.168.1.0/24 dev lo
sudo iptables -t nat -A POSTROUTING -s 192.168.1.0/24 -j MASQUERADE

# Generate traffic from client IP (simulate VPN packet injection)
sudo hping3 -a 192.168.1.100 -S -p 80 -c 1 8.8.8.8

# Check if conntrack entry was created
cat /proc/net/nf_conntrack | grep 192.168
```

## Alternative: Check with conntrack command
```bash
# List all connections
sudo conntrack -L

# List connections for specific subnet
sudo conntrack -L | grep 192.168

# Monitor connections in real-time
sudo conntrack -E
```

## Why This Matters for VPN

Without connection tracking:
1. **NAT won't work properly** - Linux can't reverse address translations
2. **Return traffic gets lost** - No way to map return packets back to original client
3. **BPF filter captures nothing** - Return packets never arrive at client IPs

The VPN flow depends on this sequence:
1. Client sends: `192.168.1.100 → 8.8.8.8` (through tunnel)
2. Server injects: `192.168.1.100 → 8.8.8.8` (raw socket)
3. **Linux NAT + conntrack**: Rewrites to `SERVER_IP → 8.8.8.8` and remembers mapping
4. Return traffic: `8.8.8.8 → SERVER_IP` 
5. **Linux conntrack**: Reverses NAT to `8.8.8.8 → 192.168.1.100`
6. **BPF filter captures**: `8.8.8.8 → 192.168.1.100`
7. Server forwards back to client

**Step 5 fails without conntrack!**

## Quick Test Script

```bash
#!/bin/bash
echo "🔍 Checking connection tracking availability..."

# Check if conntrack file exists
if [ -f /proc/net/nf_conntrack ]; then
    echo "✅ Connection tracking file found"
    echo "Current entries: $(wc -l < /proc/net/nf_conntrack)"
else
    echo "❌ Connection tracking not available"
    echo "Trying to load module..."
    sudo modprobe nf_conntrack 2>/dev/null
    if [ -f /proc/net/nf_conntrack ]; then
        echo "✅ Module loaded successfully"
    else
        echo "❌ Failed to load conntrack module"
        echo "You may need to install conntrack-tools package"
    fi
fi

# Check conntrack command
if command -v conntrack >/dev/null 2>&1; then
    echo "✅ conntrack command available"
    echo "Active connections: $(sudo conntrack -C 2>/dev/null || echo 'unknown')"
else
    echo "❌ conntrack command not found"
    echo "Install with: sudo apt-get install conntrack"
fi
```

## Next Steps

1. **Fix conntrack first** - The VPN cannot work without it
2. **Test conntrack** - Verify it creates entries for NAT traffic
3. **Then test VPN** - BPF filter should start capturing return traffic

Run the solutions above and let me know what you find!
