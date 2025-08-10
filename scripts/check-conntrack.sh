#!/bin/bash

echo "🔍 TVPN Connection Tracking Check"
echo "================================="

# Check if conntrack file exists
if [ -f /proc/net/nf_conntrack ]; then
    echo "✅ Connection tracking file found"
    entries=$(wc -l < /proc/net/nf_conntrack)
    echo "   Current entries: $entries"
    
    if [ $entries -gt 1 ]; then
        echo "   Sample entries:"
        head -3 /proc/net/nf_conntrack | sed 's/^/   /'
    fi
else
    echo "❌ Connection tracking NOT available"
    echo ""
    echo "🔧 Attempting to fix..."
    
    # Try loading modules
    echo "Loading nf_conntrack module..."
    if sudo modprobe nf_conntrack 2>/dev/null; then
        echo "✅ nf_conntrack module loaded"
    else
        echo "❌ Failed to load nf_conntrack module"
    fi
    
    echo "Loading nf_conntrack_ipv4 module..."
    if sudo modprobe nf_conntrack_ipv4 2>/dev/null; then
        echo "✅ nf_conntrack_ipv4 module loaded"
    else
        echo "⚠️  nf_conntrack_ipv4 module not available (may not be needed on newer kernels)"
    fi
    
    # Check again
    if [ -f /proc/net/nf_conntrack ]; then
        echo "✅ Connection tracking now available!"
        echo "   Entries: $(wc -l < /proc/net/nf_conntrack)"
    else
        echo "❌ Still no connection tracking"
        echo ""
        echo "🚨 CRITICAL: VPN will NOT work without connection tracking!"
        echo ""
        echo "Please install conntrack tools:"
        echo "  Ubuntu/Debian: sudo apt-get install conntrack"
        echo "  CentOS/RHEL:   sudo yum install conntrack-tools"
        echo ""
        echo "Then reboot or manually load kernel modules."
        exit 1
    fi
fi

echo ""
echo "🔍 Testing conntrack command..."
if command -v conntrack >/dev/null 2>&1; then
    echo "✅ conntrack command available"
    total=$(sudo conntrack -C 2>/dev/null || echo "unknown")
    echo "   Total tracked connections: $total"
else
    echo "⚠️  conntrack command not found"
    echo "   Install with: sudo apt-get install conntrack"
fi

echo ""
echo "🧪 Testing NAT with connection tracking..."
echo "Setting up test environment..."

# Set up test routes and NAT
sudo ip route add 192.168.1.0/24 dev lo 2>/dev/null || true
sudo iptables -t nat -C POSTROUTING -s 192.168.1.0/24 -j MASQUERADE 2>/dev/null || \
    sudo iptables -t nat -A POSTROUTING -s 192.168.1.0/24 -j MASQUERADE

echo "Generating test traffic from client IP..."
if command -v hping3 >/dev/null 2>&1; then
    # Generate traffic that should create conntrack entry
    sudo hping3 -a 192.168.1.100 -S -p 80 -c 1 8.8.8.8 >/dev/null 2>&1 &
    sleep 1
    
    echo "Checking for conntrack entries..."
    entries=$(cat /proc/net/nf_conntrack | grep 192.168 | wc -l)
    if [ $entries -gt 0 ]; then
        echo "✅ Connection tracking working! Found $entries entries:"
        cat /proc/net/nf_conntrack | grep 192.168 | head -2 | sed 's/^/   /'
    else
        echo "❌ No conntrack entries found for test traffic"
        echo "   This indicates NAT or conntrack is not working properly"
    fi
else
    echo "⚠️  hping3 not available for testing"
    echo "   Install with: sudo apt-get install hping3"
    echo "   Manual test: ping from 192.168.1.100 should create entries"
fi

echo ""
echo "📋 Summary:"
if [ -f /proc/net/nf_conntrack ]; then
    echo "✅ Connection tracking is available"
    echo "✅ VPN should be able to capture return traffic"
    echo ""
    echo "Next steps:"
    echo "1. Start TVPN server"
    echo "2. Connect client and generate traffic"
    echo "3. Check server logs for captured packets"
else
    echo "❌ Connection tracking is NOT available"
    echo "❌ VPN will NOT work until this is fixed"
    echo ""
    echo "Required actions:"
    echo "1. Install conntrack: sudo apt-get install conntrack"
    echo "2. Load modules: sudo modprobe nf_conntrack"
    echo "3. Re-run this script to verify"
fi
