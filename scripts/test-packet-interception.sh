#!/bin/bash

echo "🧪 Testing VPN Packet Interception"
echo "=================================="

CLIENT_IP="192.168.1.100"  # Replace with your actual client IP
TARGET="8.8.8.8"

echo "1. Testing BEFORE VPN (should work normally):"
echo "   ping -c 1 $TARGET"
ping -c 1 $TARGET
echo ""

echo "2. Manually adding iptables rule to simulate VPN interception:"
echo "   iptables -A OUTPUT -s $CLIENT_IP -d $TARGET -j DROP"
sudo iptables -A OUTPUT -s $CLIENT_IP -d $TARGET -j DROP

echo ""
echo "3. Testing AFTER blocking rule (should fail if rule works):"
echo "   ping -c 1 $TARGET"
ping -c 1 $TARGET
echo ""

echo "4. Removing the rule:"
echo "   iptables -D OUTPUT -s $CLIENT_IP -d $TARGET -j DROP"
sudo iptables -D OUTPUT -s $CLIENT_IP -d $TARGET -j DROP

echo ""
echo "5. Testing AFTER removing rule (should work again):"
echo "   ping -c 1 $TARGET"
ping -c 1 $TARGET
echo ""

echo "✅ If step 3 failed and steps 1,5 worked, packet interception will work!"
echo "✅ Run the VPN client to see it automatically block direct traffic"
