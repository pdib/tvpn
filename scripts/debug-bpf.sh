#!/bin/bash

# Debug script specifically for BPF filter issues

echo "🔍 TVPN BPF Filter Debug Script"
echo "=============================="

CLIENT_IP="192.168.1.100"
TARGET_HOST="8.8.8.8"

echo "Testing BPF filter capture step-by-step..."

echo -e "\n1. Testing basic connectivity:"
echo "Pinging target from server..."
ping -c 2 $TARGET_HOST

echo -e "\n2. Testing if client IP responds:"
echo "Checking if client IP is reachable..."
ping -c 1 -W 1 $CLIENT_IP && echo "✓ Client IP reachable" || echo "✗ Client IP not reachable"

echo -e "\n3. Testing raw packet injection simulation:"
echo "Using hping3 to simulate traffic from client IP to target..."
if command -v hping3 >/dev/null 2>&1; then
    echo "Simulating packet from $CLIENT_IP to $TARGET_HOST..."
    # This simulates what the VPN server would inject
    hping3 -S -a $CLIENT_IP -p 80 -c 1 $TARGET_HOST
    echo "If this works, you should see return traffic to $CLIENT_IP"
else
    echo "hping3 not installed. Install with: apt-get install hping3"
fi

echo -e "\n4. Monitoring return traffic in real-time:"
echo "Starting packet capture for return traffic..."
echo "Press Ctrl+C to stop monitoring"
echo ""
echo "Filter: dst host $CLIENT_IP"
echo "This should show packets coming back to the client IP"
echo ""

# Run tcpdump with the same filter as our BPF
tcpdump -i any -n "dst host $CLIENT_IP" | while read line; do
    echo "[$(date '+%H:%M:%S')] $line"
done
