#!/bin/bash
# Return Traffic Testing Tool for TVPN
# Tests the complete bidirectional packet flow

set -e

echo "🧪 TVPN Return Traffic Test Suite"
echo "=================================="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Test configuration
CLIENT_IP="192.168.1.100"
CLIENT_SUBNET="192.168.1.0/24"
TEST_DEST="8.8.8.8"

echo "📋 Configuration:"
echo "   Client IP: $CLIENT_IP"
echo "   Client Subnet: $CLIENT_SUBNET"
echo "   Test Destination: $TEST_DEST"
echo ""

# Check if running as root
if [ "$EUID" -ne 0 ]; then 
    echo -e "${RED}❌ Please run as root (required for network configuration)${NC}"
    exit 1
fi

echo -e "${GREEN}✓ Running as root${NC}"

# Test 1: Check IP forwarding
echo ""
echo "Test 1: IP Forwarding"
echo "---------------------"
FORWARD=$(cat /proc/sys/net/ipv4/ip_forward)
if [ "$FORWARD" -eq 1 ]; then
    echo -e "${GREEN}✓ IP forwarding is enabled${NC}"
else
    echo -e "${YELLOW}⚠ IP forwarding is disabled${NC}"
    echo "  Enabling IP forwarding..."
    echo 1 > /proc/sys/net/ipv4/ip_forward
    echo -e "${GREEN}✓ IP forwarding enabled${NC}"
fi

# Test 2: Check routing
echo ""
echo "Test 2: Routing Table"
echo "--------------------"
if ip route show | grep -q "$CLIENT_SUBNET"; then
    echo -e "${GREEN}✓ Route for $CLIENT_SUBNET exists:${NC}"
    ip route show | grep "$CLIENT_SUBNET" | sed 's/^/  /'
else
    echo -e "${YELLOW}⚠ No route for $CLIENT_SUBNET${NC}"
    echo "  Adding route..."
    ip route add $CLIENT_SUBNET dev lo
    echo -e "${GREEN}✓ Route added${NC}"
fi

# Test 3: Check NAT rules
echo ""
echo "Test 3: NAT Configuration"
echo "------------------------"
if iptables -t nat -L POSTROUTING -n | grep -q "$CLIENT_SUBNET"; then
    echo -e "${GREEN}✓ NAT rule exists for $CLIENT_SUBNET${NC}"
else
    echo -e "${YELLOW}⚠ No NAT rule for $CLIENT_SUBNET${NC}"
    echo "  Adding MASQUERADE rule..."
    iptables -t nat -A POSTROUTING -s $CLIENT_SUBNET -j MASQUERADE
    echo -e "${GREEN}✓ NAT rule added${NC}"
fi

# Test 4: Add client IP to loopback
echo ""
echo "Test 4: Client IP Assignment"
echo "----------------------------"
if ip addr show lo | grep -q "$CLIENT_IP"; then
    echo -e "${GREEN}✓ Client IP $CLIENT_IP already assigned to lo${NC}"
else
    echo -e "${YELLOW}⚠ Client IP not on loopback${NC}"
    echo "  Adding $CLIENT_IP to loopback..."
    ip addr add ${CLIENT_IP}/32 dev lo
    echo -e "${GREEN}✓ Client IP added to loopback${NC}"
fi

# Test 5: Test connectivity
echo ""
echo "Test 5: Basic Connectivity"
echo "-------------------------"
echo "Testing ping to $TEST_DEST..."
if ping -c 1 -W 2 $TEST_DEST > /dev/null 2>&1; then
    echo -e "${GREEN}✓ Internet connectivity working${NC}"
else
    echo -e "${RED}❌ Cannot reach $TEST_DEST${NC}"
    echo "  Check your internet connection"
fi

# Test 6: Traffic generation test
echo ""
echo "Test 6: Return Traffic Capture Test"
echo "-----------------------------------"
echo "This test will:"
echo "  1. Start tcpdump to monitor return traffic"
echo "  2. Send a packet FROM $CLIENT_IP"
echo "  3. Check if return traffic is captured"
echo ""
echo "Press Enter to start the test (or Ctrl+C to skip)"
read

echo "Starting tcpdump in background..."
timeout 10 tcpdump -i any -n "dst host $CLIENT_IP" -c 5 > /tmp/tvpn_tcpdump.log 2>&1 &
TCPDUMP_PID=$!
sleep 2

echo "Sending test packet from $CLIENT_IP to $TEST_DEST..."
# Use nc with the client IP as source
timeout 5 bash -c "exec 3<>/dev/tcp/$TEST_DEST/53 && echo -e '\x00\x01' >&3" 2>/dev/null || true

sleep 3

# Check tcpdump results
if [ -f /tmp/tvpn_tcpdump.log ]; then
    CAPTURED=$(cat /tmp/tvpn_tcpdump.log | wc -l)
    if [ "$CAPTURED" -gt 0 ]; then
        echo -e "${GREEN}✓ Captured $CAPTURED packet(s) destined for $CLIENT_IP${NC}"
        echo "  Sample output:"
        cat /tmp/tvpn_tcpdump.log | head -n 3 | sed 's/^/    /'
    else
        echo -e "${YELLOW}⚠ No return traffic captured${NC}"
        echo "  This might mean:"
        echo "    - NAT is not rewriting destination IP"
        echo "    - Packets are being routed differently"
        echo "    - The test packet didn't elicit a response"
    fi
fi

# Cleanup
kill $TCPDUMP_PID 2>/dev/null || true

# Test 7: Connection tracking
echo ""
echo "Test 7: Connection Tracking"
echo "--------------------------"
if [ -f /proc/net/nf_conntrack ]; then
    CONNECTIONS=$(cat /proc/net/nf_conntrack | grep "$CLIENT_SUBNET" | wc -l)
    if [ "$CONNECTIONS" -gt 0 ]; then
        echo -e "${GREEN}✓ Found $CONNECTIONS connection(s) in conntrack for $CLIENT_SUBNET${NC}"
        echo "  Sample entries:"
        cat /proc/net/nf_conntrack | grep "$CLIENT_SUBNET" | head -n 3 | sed 's/^/    /'
    else
        echo -e "${YELLOW}⚠ No connections found in conntrack${NC}"
        echo "  This is normal if no traffic has been sent yet"
    fi
else
    echo -e "${YELLOW}⚠ Connection tracking not available${NC}"
fi

# Summary
echo ""
echo "=================================="
echo "🏁 Test Suite Complete"
echo "=================================="
echo ""
echo "Next steps:"
echo "1. Start the TVPN server: cargo run --release --bin tvpn-server"
echo "2. Start the TVPN client on another machine"
echo "3. Monitor server logs for return traffic capture"
echo ""
echo "Debug commands:"
echo "  # Monitor return traffic:"
echo "  sudo tcpdump -i any -n 'dst host $CLIENT_IP' -v"
echo ""
echo "  # Watch connection tracking:"
echo "  watch 'cat /proc/net/nf_conntrack | grep $CLIENT_SUBNET'"
echo ""
echo "  # Check routes:"
echo "  ip route get $CLIENT_IP"
echo ""
