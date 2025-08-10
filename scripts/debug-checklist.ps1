# TVPN Server Testing and Debugging PowerShell Script
# Run this in WSL or Linux environment where the server runs

Write-Host "🔍 TVPN Server Debug Checklist" -ForegroundColor Cyan
Write-Host "=============================" -ForegroundColor Cyan

$CLIENT_IP = "192.168.1.100"
$TARGET_HOST = "8.8.8.8"

Write-Host "`n📋 Step-by-step debugging checklist:" -ForegroundColor Yellow

Write-Host "`n1. Verify server is running with enhanced debugging:"
Write-Host "   cargo run --bin tvpn-server" -ForegroundColor Gray
Write-Host "   Look for log messages showing BPF filter setup"

Write-Host "`n2. Test network configuration:"
Write-Host "   # Check if client route exists:" -ForegroundColor Gray
Write-Host "   ip route show | grep 192.168.1" -ForegroundColor Gray
Write-Host "   # Should show: 192.168.1.0/24 dev lo scope link" -ForegroundColor Gray

Write-Host "`n3. Test NAT configuration:"
Write-Host "   # Check NAT rules:" -ForegroundColor Gray
Write-Host "   iptables -t nat -L POSTROUTING -n" -ForegroundColor Gray
Write-Host "   # Should show MASQUERADE rule for 192.168.1.0/24" -ForegroundColor Gray

Write-Host "`n4. Test IP forwarding:"
Write-Host "   cat /proc/sys/net/ipv4/ip_forward" -ForegroundColor Gray
Write-Host "   # Should output: 1" -ForegroundColor Gray

Write-Host "`n5. Test basic connectivity:"
Write-Host "   ping -c 2 $TARGET_HOST" -ForegroundColor Gray
Write-Host "   # Verify internet connectivity works" -ForegroundColor Gray

Write-Host "`n6. Test if client IP is routable:"
Write-Host "   ping -c 1 $CLIENT_IP" -ForegroundColor Gray
Write-Host "   # This might timeout, but routing should be set up" -ForegroundColor Gray

Write-Host "`n7. Simulate return traffic manually:"
Write-Host "   # In one terminal, monitor for return traffic:" -ForegroundColor Gray
Write-Host "   tcpdump -i any -n `"dst host $CLIENT_IP`"" -ForegroundColor Gray
Write-Host "   # In another terminal, simulate injected packet:" -ForegroundColor Gray
Write-Host "   hping3 -S -a $CLIENT_IP -p 80 -c 1 $TARGET_HOST" -ForegroundColor Gray

Write-Host "`n8. Check connection tracking:"
Write-Host "   cat /proc/net/nf_conntrack | grep 192.168" -ForegroundColor Gray
Write-Host "   # Look for established connections from client subnet" -ForegroundColor Gray

Write-Host "`n9. Debug BPF filter specifically:"
Write-Host "   # Start server and look for these log messages:" -ForegroundColor Gray
Write-Host "   - '🔄 Updating BPF filter for clients: [ip1, ip2, ...]'" -ForegroundColor Gray
Write-Host "   - '🔍 Captured packet: src_ip → dst_ip (protocol)'" -ForegroundColor Gray
Write-Host "   - '⏰ No packets captured in last 30 seconds'" -ForegroundColor Gray

Write-Host "`n10. If still no traffic, check interfaces:"
Write-Host "   ip link show" -ForegroundColor Gray
Write-Host "   # Verify network interfaces are up" -ForegroundColor Gray

Write-Host "`n🚨 Common Issues:" -ForegroundColor Red
Write-Host "   - IP forwarding not enabled (should be 1)" -ForegroundColor Yellow
Write-Host "   - Missing NAT rule for client subnet" -ForegroundColor Yellow
Write-Host "   - No route for client subnet to loopback" -ForegroundColor Yellow
Write-Host "   - Running without root privileges" -ForegroundColor Yellow
Write-Host "   - Firewall blocking traffic" -ForegroundColor Yellow

Write-Host "`n✅ Success Indicators:" -ForegroundColor Green
Write-Host "   - Client registration logged on connection" -ForegroundColor Gray
Write-Host "   - BPF filter updates logged" -ForegroundColor Gray
Write-Host "   - Packet captures logged with IP details" -ForegroundColor Gray
Write-Host "   - Connection tracking entries appear" -ForegroundColor Gray

Write-Host "`n📝 Quick Setup Commands:" -ForegroundColor Magenta
Write-Host "   # Enable forwarding and set up NAT:" -ForegroundColor Gray
Write-Host "   echo 1 > /proc/sys/net/ipv4/ip_forward" -ForegroundColor Gray
Write-Host "   ip route add 192.168.1.0/24 dev lo" -ForegroundColor Gray
Write-Host "   iptables -t nat -A POSTROUTING -s 192.168.1.0/24 -j MASQUERADE" -ForegroundColor Gray

Write-Host "`nRun these commands in your Linux environment and check each step!" -ForegroundColor Cyan
