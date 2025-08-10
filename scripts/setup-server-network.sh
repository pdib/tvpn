#!/bin/bash

# TVPN Server Network Setup and Testing Script

echo "🔧 TVPN Server Network Configuration & Testing"
echo "==============================================="

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

CLIENT_SUBNET="192.168.1.0/24"
CLIENT_IP="192.168.1.100"

echo -e "${BLUE}Step 1: Current Network Configuration${NC}"
echo "Current routing table:"
ip route show | grep -E "(default|192\.168)"

echo -e "\nCurrent NAT rules:"
iptables -t nat -L POSTROUTING -n -v | grep -E "(MASQUERADE|192\.168)" || echo "No NAT rules found"

echo -e "\nIP forwarding status:"
cat /proc/sys/net/ipv4/ip_forward

echo -e "\n${BLUE}Step 2: Setting up VPN routes${NC}"
echo "Adding route for client subnet to loopback..."
if ip route add $CLIENT_SUBNET dev lo 2>/dev/null; then
    echo -e "${GREEN}✓ Route added successfully${NC}"
else
    echo -e "${YELLOW}Route may already exist${NC}"
fi

echo -e "\n${BLUE}Step 3: Setting up NAT${NC}"
echo "Enabling IP forwarding..."
echo 1 > /proc/sys/net/ipv4/ip_forward
echo -e "${GREEN}✓ IP forwarding enabled${NC}"

echo "Adding NAT rule for client subnet..."
if iptables -t nat -C POSTROUTING -s $CLIENT_SUBNET -j MASQUERADE 2>/dev/null; then
    echo -e "${YELLOW}NAT rule already exists${NC}"
else
    iptables -t nat -A POSTROUTING -s $CLIENT_SUBNET -j MASQUERADE
    echo -e "${GREEN}✓ NAT rule added${NC}"
fi

echo -e "\n${BLUE}Step 4: Testing Configuration${NC}"
echo "Testing if client IP is routable..."
if ping -c 1 -W 1 $CLIENT_IP >/dev/null 2>&1; then
    echo -e "${GREEN}✓ Client IP $CLIENT_IP is reachable${NC}"
else
    echo -e "${RED}✗ Client IP $CLIENT_IP is NOT reachable${NC}"
    echo "This suggests routing is not configured correctly"
fi

echo -e "\nTesting network interface discovery..."
echo "Available network interfaces:"
ip link show | grep -E "^[0-9]+:" | while read line; do
    iface=$(echo $line | cut -d: -f2 | tr -d ' ')
    echo "  - $iface"
done

echo -e "\n${BLUE}Step 5: Testing Packet Capture${NC}"
echo "Testing basic packet capture on all interfaces..."
echo "This will capture 3 packets to verify pcap is working:"
timeout 5 tcpdump -i any -c 3 -n ip 2>/dev/null || {
    echo -e "${RED}✗ Packet capture failed${NC}"
    echo "Make sure you're running as root and pcap is installed"
    exit 1
}
echo -e "${GREEN}✓ Packet capture working${NC}"

echo -e "\n${BLUE}Step 6: Manual Return Traffic Test${NC}"
echo "To test return traffic capture manually:"
echo "1. In another terminal, run:"
echo "   sudo tcpdump -i any -n \"dst host $CLIENT_IP\""
echo ""
echo "2. Then trigger traffic from client or simulate with:"
echo "   ping $CLIENT_IP"
echo ""
echo "You should see packets in the tcpdump output"

echo -e "\n${BLUE}Step 7: Connection Tracking Test${NC}"
echo "Current connection tracking entries for client subnet:"
if [ -f /proc/net/nf_conntrack ]; then
    grep "192\.168\." /proc/net/nf_conntrack | head -5 || echo "No conntrack entries found"
else
    echo "Connection tracking not available"
fi

echo -e "\n${GREEN}Network setup complete!${NC}"
echo -e "\n${YELLOW}Next steps:${NC}"
echo "1. Start the TVPN server"
echo "2. Connect a client and send some traffic"
echo "3. Check server logs for:"
echo "   - Client registration messages"
echo "   - BPF filter updates"
echo "   - Captured packet messages"
echo ""
echo "4. If no packets are captured, run:"
echo "   sudo tcpdump -i any -n \"dst host $CLIENT_IP\""
echo "   to verify return traffic is actually arriving"

echo -e "\n${BLUE}Debug Commands:${NC}"
echo "# Monitor connection tracking:"
echo "watch \"cat /proc/net/nf_conntrack | grep 192.168\""
echo ""
echo "# Monitor all traffic to client IP:"
echo "sudo tcpdump -i any -n host $CLIENT_IP"
echo ""
echo "# Test client reachability:"
echo "ping $CLIENT_IP"
