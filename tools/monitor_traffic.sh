#!/bin/bash
# Real-time TVPN Traffic Monitor
# Shows live stats of client connections and packet flow

CLIENT_SUBNET="192.168.1.0/24"

echo "🔍 TVPN Traffic Monitor"
echo "======================"
echo "Monitoring client subnet: $CLIENT_SUBNET"
echo "Press Ctrl+C to stop"
echo ""

# Function to count active connections
count_connections() {
    if [ -f /proc/net/nf_conntrack ]; then
        grep -c "$CLIENT_SUBNET" /proc/net/nf_conntrack 2>/dev/null || echo "0"
    else
        echo "N/A"
    fi
}

# Function to list active client IPs
list_clients() {
    if [ -f /proc/net/nf_conntrack ]; then
        grep "$CLIENT_SUBNET" /proc/net/nf_conntrack 2>/dev/null | \
            grep -oP 'src=192\.168\.1\.\d+' | \
            sort -u | \
            sed 's/src=//' | \
            tr '\n' ',' | \
            sed 's/,$//'
    fi
}

# Main monitoring loop
while true; do
    clear
    echo "🔍 TVPN Traffic Monitor - $(date '+%H:%M:%S')"
    echo "=============================================="
    echo ""
    
    # Connection stats
    CONN_COUNT=$(count_connections)
    CLIENTS=$(list_clients)
    
    echo "📊 Connection Statistics:"
    echo "   Active Connections: $CONN_COUNT"
    if [ -n "$CLIENTS" ]; then
        echo "   Active Clients: $CLIENTS"
    else
        echo "   Active Clients: None"
    fi
    echo ""
    
    # Recent return traffic (last 5 seconds)
    echo "🔙 Recent Return Traffic (last 5 sec):"
    echo "   Capturing packets destined for $CLIENT_SUBNET..."
    timeout 5 tcpdump -i any -n -c 10 "dst net $CLIENT_SUBNET" 2>/dev/null | \
        grep -v "tcpdump" | \
        tail -n 10 | \
        sed 's/^/   /' || echo "   No packets captured"
    
    echo ""
    echo "Press Ctrl+C to stop monitoring..."
    
    sleep 10
done
