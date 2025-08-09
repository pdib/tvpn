# TVPN Server Setup Guide

This guide provides detailed instructions for setting up the TVPN server on a Linux VM or VPS.

## Server Requirements

### Hardware Requirements
- **CPU**: 1 core minimum (2+ cores recommended)
- **RAM**: 1 GB minimum (2 GB recommended)
- **Storage**: 10 GB minimum
- **Network**: Public IP address with stable connection

### Software Requirements
- **OS**: Ubuntu 20.04+, Debian 11+, or CentOS 8+
- **Access**: Root or sudo privileges
- **Rust**: For building the server binary

### Network Requirements
- **Public IP**: Static public IP address
- **Ports**: UDP 51820 must be accessible
- **Bandwidth**: Depends on usage (recommend 100+ Mbps)

## Pre-Installation Setup

### 1. Server Preparation

Update your system:
```bash
sudo apt update && sudo apt upgrade -y
```

Install essential tools:
```bash
sudo apt install -y curl wget git build-essential iproute2 iptables
```

### 2. Install Rust

Install Rust toolchain:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 3. Configure Firewall

#### Using UFW (Ubuntu/Debian)
```bash
# Enable firewall
sudo ufw enable

# Allow SSH
sudo ufw allow 22/tcp

# Allow VPN traffic
sudo ufw allow 51820/udp

# Check status
sudo ufw status
```

#### Using firewalld (CentOS/RHEL)
```bash
# Enable firewall
sudo systemctl enable --now firewalld

# Allow VPN traffic
sudo firewall-cmd --permanent --add-port=51820/udp
sudo firewall-cmd --reload
```

## TVPN Server Installation

### 1. Download and Build

Clone the repository:
```bash
git clone https://github.com/yourusername/tvpn.git
cd tvpn
```

Build the server:
```bash
cargo build --release --bin tvpn-server
```

### 2. Install Binary

Copy binary to system location:
```bash
sudo cp target/release/tvpn-server /usr/local/bin/
sudo chmod +x /usr/local/bin/tvpn-server
```

### 3. Create TUN Interface

```bash
# Create TUN interface
sudo ip tuntap add mode tun dev tun0

# Assign IP address
sudo ip addr add 10.8.0.1/24 dev tun0

# Bring interface up
sudo ip link set tun0 up

# Make persistent across reboots
echo 'ip tuntap add mode tun dev tun0' | sudo tee -a /etc/rc.local
echo 'ip addr add 10.8.0.1/24 dev tun0' | sudo tee -a /etc/rc.local
echo 'ip link set tun0 up' | sudo tee -a /etc/rc.local
sudo chmod +x /etc/rc.local
```

## Configuration

### 1. Create Configuration Directory

```bash
sudo mkdir -p /etc/tvpn
sudo mkdir -p /var/log/tvpn
```

### 2. Server Configuration

Create the main configuration file:
```bash
sudo tee /etc/tvpn/server.toml << 'EOF'
[server]
# Server listening configuration
listen_address = "0.0.0.0"
listen_port = 51820

# TUN interface configuration
tun_interface = "tun0"
tun_address = "10.8.0.1/24"
client_network = "10.8.0.0/24"

[security]
# Pre-shared key for Phase 1 (32 characters)
# Generate with: openssl rand -base64 32
preshared_key = "REPLACE_WITH_RANDOM_32_CHAR_KEY!!"

# Encryption settings
cipher = "aes-256-gcm"
auth_tag_size = 16

[logging]
level = "info"
file = "/var/log/tvpn/server.log"
max_size = "100MB"
max_files = 5

[network]
# Enable IP forwarding
ip_forward = true

# DNS servers to use
dns_servers = ["1.1.1.1", "8.8.8.8"]
EOF
```

### 3. Generate Secure Key

Generate a secure pre-shared key:
```bash
# Generate random key
PRESHARED_KEY=$(openssl rand -base64 32)
echo "Generated key: $PRESHARED_KEY"

# Update configuration with the key
sudo sed -i "s/REPLACE_WITH_RANDOM_32_CHAR_KEY!!/$PRESHARED_KEY/" /etc/tvpn/server.toml
```

**Save this key** - you'll need it for client configuration!

### 4. Network Configuration

Enable IP forwarding:
```bash
echo 'net.ipv4.ip_forward=1' | sudo tee -a /etc/sysctl.conf
echo 'net.ipv4.conf.all.accept_redirects=0' | sudo tee -a /etc/sysctl.conf
echo 'net.ipv4.conf.all.send_redirects=0' | sudo tee -a /etc/sysctl.conf
sudo sysctl -p
```

Configure NAT rules:
```bash
# Get primary network interface
INTERFACE=$(ip route | grep default | awk '{print $5}' | head -n1)
echo "Primary interface: $INTERFACE"

# Add iptables rules
sudo iptables -t nat -A POSTROUTING -s 10.8.0.0/24 -o $INTERFACE -j MASQUERADE
sudo iptables -A FORWARD -i tun0 -o $INTERFACE -j ACCEPT
sudo iptables -A FORWARD -i $INTERFACE -o tun0 -j ACCEPT

# Save rules (Ubuntu/Debian)
sudo iptables-save | sudo tee /etc/iptables/rules.v4

# Make iptables rules persistent
sudo apt install -y iptables-persistent
```

## Configuration

### 1. Generate Certificates

Run the certificate generation script:
```bash
sudo ./scripts/generate-certs.sh
```

This creates:
- `/etc/tvpn/certs/ca.crt` - Root CA certificate
- `/etc/tvpn/certs/server.crt` - Server certificate
- `/etc/tvpn/certs/server.key` - Server private key
- `/etc/tvpn/certs/client.crt` - Client certificate
- `/etc/tvpn/certs/client.key` - Client private key

### 2. Server Configuration

Create the main configuration file:
```bash
sudo tee /etc/tvpn/config/server.toml << 'EOF'
[server]
# Server IP address (your public IP)
public_ip = "YOUR_PUBLIC_IP"

# Internal VPN network
vpn_network = "10.8.0.0/24"
vpn_gateway = "10.8.0.1"

# Ports
ike_port = 500
nat_traversal_port = 4500

[certificates]
ca_cert = "/etc/tvpn/certs/ca.crt"
server_cert = "/etc/tvpn/certs/server.crt"
server_key = "/etc/tvpn/certs/server.key"

[security]
# Encryption settings
encryption = "aes256"
integrity = "sha256"
dh_group = "modp2048"

# Connection settings
max_clients = 10
session_timeout = 86400  # 24 hours

[logging]
level = "info"
file = "/var/log/tvpn/server.log"
max_size = "100MB"
max_files = 5

[routing]
# Enable IP forwarding
ip_forward = true

# DNS servers to push to clients
dns_servers = ["1.1.1.1", "8.8.8.8"]

# Routes to push to clients (empty = route all traffic)
pushed_routes = []
EOF
```

Replace `YOUR_PUBLIC_IP` with your actual server IP:
```bash
PUBLIC_IP=$(curl -s ifconfig.me)
sudo sed -i "s/YOUR_PUBLIC_IP/$PUBLIC_IP/g" /etc/tvpn/config/server.toml
```

### 3. strongSwan Configuration

Configure strongSwan for IKEv2:
```bash
sudo tee /etc/strongswan/ipsec.conf << 'EOF'
config setup
    charondebug="ike 1, knl 1, cfg 0"
    uniqueids=no

conn ikev2-vpn
    auto=add
    compress=no
    type=tunnel
    keyexchange=ikev2
    fragmentation=yes
    forceencaps=yes
    
    # Server side
    left=%any
    leftid=@vpn.server
    leftcert=server.crt
    leftsendcert=always
    leftsubnet=0.0.0.0/0
    
    # Client side  
    right=%any
    rightid=%any
    rightsourceip=10.8.0.0/24
    rightdns=1.1.1.1,8.8.8.8
    rightsendcert=never
    
    # Security
    ike=aes256-sha256-modp2048!
    esp=aes256-sha256!
    dpdaction=clear
    dpddelay=300s
    rekey=no
EOF
```

Configure strongSwan secrets:
```bash
sudo tee /etc/strongswan/ipsec.secrets << 'EOF'
: RSA "server.key"
EOF
```

Copy certificates to strongSwan directory:
```bash
sudo cp /etc/tvpn/certs/server.crt /etc/strongswan/ipsec.d/certs/
sudo cp /etc/tvpn/certs/server.key /etc/strongswan/ipsec.d/private/
sudo cp /etc/tvpn/certs/ca.crt /etc/strongswan/ipsec.d/cacerts/
```

### 4. Network Configuration

Enable IP forwarding:
```bash
echo 'net.ipv4.ip_forward=1' | sudo tee -a /etc/sysctl.conf
echo 'net.ipv4.conf.all.accept_redirects=0' | sudo tee -a /etc/sysctl.conf
echo 'net.ipv4.conf.all.send_redirects=0' | sudo tee -a /etc/sysctl.conf
sudo sysctl -p
```

Configure NAT rules:
```bash
# Get primary network interface
INTERFACE=$(ip route | grep default | awk '{print $5}' | head -n1)

# Add iptables rules
sudo iptables -t nat -A POSTROUTING -s 10.8.0.0/24 -o $INTERFACE -j MASQUERADE
sudo iptables -A FORWARD -s 10.8.0.0/24 -j ACCEPT
sudo iptables -A FORWARD -d 10.8.0.0/24 -j ACCEPT

# Save rules
sudo iptables-save | sudo tee /etc/iptables/rules.v4
```

## Service Setup

### 1. Create systemd Service

Create the service file:
```bash
sudo tee /etc/systemd/system/tvpn-server.service << 'EOF'
[Unit]
Description=TVPN Server
After=network.target
Wants=network.target

[Service]
Type=simple
User=root
ExecStart=/usr/local/bin/tvpn-server --config /etc/tvpn/config/server.toml
Restart=always
RestartSec=5
StandardOutput=journal
StandardError=journal

# Security settings
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/log/tvpn /etc/tvpn

[Install]
WantedBy=multi-user.target
EOF
```

### 2. Enable and Start Services

```bash
# Reload systemd
sudo systemctl daemon-reload

# Enable and start strongSwan
sudo systemctl enable --now strongswan

# Enable and start TVPN server
sudo systemctl enable --now tvpn-server

# Check status
sudo systemctl status strongswan
sudo systemctl status tvpn-server
```

## Verification

### 1. Check Service Status

```bash
# Check if services are running
sudo systemctl status tvpn-server strongswan

# Check strongSwan status
sudo ipsec status
sudo ipsec statusall
```

### 2. Check Logs

```bash
# TVPN server logs
sudo journalctl -u tvpn-server -f

# strongSwan logs
sudo journalctl -u strongswan -f

# System logs
tail -f /var/log/auth.log
```

### 3. Network Verification

```bash
# Check if IP forwarding is enabled
cat /proc/sys/net/ipv4/ip_forward  # Should output: 1

# Check iptables rules
sudo iptables -t nat -L
sudo iptables -L FORWARD

# Check listening ports
sudo netstat -ulnp | grep :500
sudo netstat -ulnp | grep :4500
```

## Maintenance

### Daily Monitoring

Create a monitoring script:
```bash
sudo tee /usr/local/bin/tvpn-status.sh << 'EOF'
#!/bin/bash
echo "=== TVPN Server Status ==="
systemctl is-active tvpn-server strongswan
echo ""
echo "=== Active Connections ==="
sudo ipsec status
echo ""
echo "=== Resource Usage ==="
free -h
df -h /
echo ""
echo "=== Recent Logs ==="
journalctl -u tvpn-server --since "1 hour ago" --no-pager | tail -10
EOF

sudo chmod +x /usr/local/bin/tvpn-status.sh
```

### Log Rotation

Configure log rotation:
```bash
sudo tee /etc/logrotate.d/tvpn << 'EOF'
/var/log/tvpn/*.log {
    daily
    missingok
    rotate 7
    compress
    delaycompress
    notifempty
    copytruncate
}
EOF
```

### Certificate Renewal

Certificates expire in 1 year. Set up a renewal reminder:
```bash
# Add to crontab
echo "0 0 1 * * /usr/local/bin/check-cert-expiry.sh" | sudo crontab -
```

## Troubleshooting

### Common Issues

1. **Service won't start**: Check configuration syntax and file permissions
2. **Clients can't connect**: Verify firewall rules and certificate validity
3. **No internet access**: Check NAT rules and IP forwarding
4. **Performance issues**: Monitor CPU/memory usage and network bandwidth

### Debug Commands

```bash
# Detailed strongSwan status
sudo ipsec statusall

# Live connection monitoring
sudo tcpdump -i any port 500 or port 4500

# Check routing table
ip route show

# Monitor active connections
sudo ss -tuln | grep :500
```

## Security Considerations

1. **Regular Updates**: Keep system and packages updated
2. **Firewall**: Only open necessary ports
3. **Monitoring**: Set up log monitoring and alerting
4. **Access Control**: Limit SSH access and use key-based authentication
5. **Certificate Security**: Protect private keys and rotate certificates regularly

## Next Steps

After server setup is complete:
1. Configure client connections using [Client Setup Guide](client-setup.md)
2. Test the connection following [User Guide](user-guide.md)
3. Set up monitoring and alerts
4. Review [Security Guide](security.md) for hardening recommendations
