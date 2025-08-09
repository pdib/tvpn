# TVPN Security Guide

This document outlines the security features, best practices, and considerations for TVPN custom UDP tunnel implementation to ensure maximum protection for your personal VPN learning project.

⚠️ **Important Security Notice:** TVPN Phase 1 is a learning implementation with basic security features. It is **NOT recommended for production use** without additional security hardening.

## Security Architecture Overview

### Current Implementation (Phase 1)

TVPN Phase 1 implements a basic security model focused on learning VPN fundamentals:

1. **Transport Layer:** Custom UDP tunnel with encryption
2. **Authentication:** Pre-shared key (PSK) authentication  
3. **Encryption:** AES-GCM-256 for data confidentiality and integrity
4. **Network Security:** Basic firewall rules

### Threat Model

**Currently Protected Against:**
- Basic traffic interception (encrypted tunnel)
- Passive network monitoring of tunneled traffic
- Simple man-in-the-middle attacks (with proper PSK management)

**NOT Protected Against (Phase 1 Limitations):**
- Forward secrecy attacks (same key used for all sessions)
- Advanced man-in-the-middle with PSK compromise
- Traffic analysis and correlation attacks
- Endpoint compromise (no endpoint security)
- Replay attacks (basic implementation)
- Side-channel attacks
- Advanced persistent threats

**Future Phases Will Address:**
- Perfect Forward Secrecy (PFS) via proper key exchange
- Certificate-based authentication
- Advanced anti-replay protection
- Traffic obfuscation
- Enhanced endpoint security

## Current Encryption Implementation

### Phase 1 Cryptographic Design

#### Data Encryption
- **Algorithm:** AES-GCM (Galois/Counter Mode)
- **Key Size:** 256-bit
- **Benefits:** Provides both confidentiality and authenticity
- **Nonce:** 96-bit random nonce per packet
- **Tag:** 128-bit authentication tag

#### Authentication
- **Method:** Pre-shared Key (PSK)
- **Key Derivation:** Direct PSK usage (Phase 1 limitation)
- **Key Length:** 256-bit (32 bytes) base64-encoded
- **Key Distribution:** Manual configuration (insecure for production)

#### Packet Structure
```
UDP Packet:
┌─────────────────┬─────────────────┬─────────────────┬─────────────────┐
│     Header      │      Nonce      │   Encrypted     │   Auth Tag      │
│    (4 bytes)    │   (12 bytes)    │     Data        │  (16 bytes)     │
└─────────────────┴─────────────────┴─────────────────┴─────────────────┘
```

**Authentication:**
- **Method:** Digital signatures with RSA or ECDSA
- **RSA Key Size:** 2048-bit minimum, 3072-bit recommended
- **ECDSA Curve:** P-256 minimum, P-384 recommended

#### ESP (Encapsulating Security Payload)
**Data Encryption:**
- **Algorithm:** AES-256-CBC or AES-256-GCM
- **Authentication:** HMAC-SHA-256 or HMAC-SHA-384
- **Perfect Forward Secrecy:** Enabled

### Cipher Suite Configuration

#### Recommended Configuration
```
IKE: AES256-SHA384-MODP2048
ESP: AES256-SHA384
```

#### High Security Configuration
```
IKE: AES256-SHA384-ECP384
ESP: AES256GCM128
```

#### Legacy Compatibility (if needed)
```
IKE: AES256-SHA256-MODP2048
ESP: AES256-SHA256
```

## Certificate Management

### Public Key Infrastructure (PKI)

#### Certificate Authority (CA)
- **Type:** Self-signed root CA
- **Key Algorithm:** RSA-4096 or ECDSA P-384
- **Validity Period:** 10 years
- **Storage:** Secure offline storage recommended

#### Server Certificate
- **Subject:** CN=vpn.server, O=TVPN
- **Key Algorithm:** RSA-2048 minimum, RSA-3072 recommended
- **Validity Period:** 2 years
- **Extensions:** 
  - Key Usage: Digital Signature, Key Encipherment
  - Extended Key Usage: Server Authentication
  - Subject Alternative Name: IP address of server

#### Client Certificate
- **Subject:** CN=client.name, O=TVPN
- **Key Algorithm:** RSA-2048 minimum, RSA-3072 recommended
- **Validity Period:** 1 year
- **Extensions:**
  - Key Usage: Digital Signature, Key Encipherment
  - Extended Key Usage: Client Authentication

### Certificate Security Best Practices

#### Generation
```bash
# Generate CA private key (keep offline!)
openssl genpkey -algorithm RSA -pkcs8 -out ca-key.pem -aes256 -pass pass:STRONG_PASSWORD

# Generate server private key
openssl genpkey -algorithm RSA -pkcs8 -out server-key.pem -aes256 -pass pass:STRONG_PASSWORD

# Use strong entropy
dd if=/dev/random bs=1 count=32 2>/dev/null | base64
```

#### Storage Security
- **CA Private Key:** Offline storage, encrypted, multiple backups
- **Server Private Key:** Encrypted storage on server only
- **Client Private Key:** Windows Certificate Store with strong protection
- **Certificates:** Can be stored unencrypted (public information)

#### Certificate Lifecycle
1. **Generation:** Use strong random number generators
2. **Distribution:** Secure channels only (SSH, HTTPS, physical media)
3. **Installation:** Verify fingerprints before installation
4. **Renewal:** Automate renewal reminders
5. **Revocation:** Implement CRL or OCSP if scaling beyond personal use

### Certificate Validation

#### Client-Side Validation
```rust
// Pseudo-code for certificate validation
fn validate_server_certificate(cert: &Certificate) -> Result<(), ValidationError> {
    // Check certificate chain
    verify_chain(cert, &ca_certificate)?;
    
    // Check validity period
    check_validity_period(cert)?;
    
    // Check subject alternative name matches server IP
    verify_san_matches_server(cert, server_ip)?;
    
    // Check key usage
    verify_key_usage(cert, KeyUsage::ServerAuth)?;
    
    Ok(())
}
```

#### Server-Side Validation
- Verify client certificate chain against trusted CA
- Check certificate revocation status
- Validate certificate purpose and key usage
- Log authentication attempts

## Network Security

### Firewall Configuration

#### Server-Side Firewall Rules
```bash
# Allow IKE (Internet Key Exchange)
iptables -A INPUT -p udp --dport 500 -j ACCEPT

# Allow IKE NAT-T (NAT Traversal)
iptables -A INPUT -p udp --dport 4500 -j ACCEPT

# Allow ESP (if not using NAT-T)
iptables -A INPUT -p esp -j ACCEPT

# Allow VPN traffic forwarding
iptables -A FORWARD -s 10.8.0.0/24 -j ACCEPT
iptables -A FORWARD -d 10.8.0.0/24 -j ACCEPT

# NAT for outbound traffic
iptables -t nat -A POSTROUTING -s 10.8.0.0/24 -o eth0 -j MASQUERADE

# Drop all other traffic
iptables -A INPUT -j DROP
iptables -A FORWARD -j DROP
```

#### Client-Side Firewall Rules
```powershell
# Allow outbound VPN traffic
New-NetFirewallRule -DisplayName "TVPN Outbound" -Direction Outbound -Protocol UDP -LocalPort 500,4500 -Action Allow

# Block all traffic when VPN is disconnected (kill switch)
New-NetFirewallRule -DisplayName "Block Internet" -Direction Outbound -Action Block -RemoteAddress 0.0.0.0-255.255.255.255
New-NetFirewallRule -DisplayName "Allow VPN Server" -Direction Outbound -Action Allow -RemoteAddress YOUR_SERVER_IP
New-NetFirewallRule -DisplayName "Allow Local Network" -Direction Outbound -Action Allow -RemoteAddress 192.168.0.0/16,10.0.0.0/8,172.16.0.0/12
```

### Network Isolation

#### VPN Network Segmentation
- **VPN Network:** 10.8.0.0/24 (isolated from server's local network)
- **Gateway:** 10.8.0.1 (server VPN interface)
- **Client Range:** 10.8.0.2 - 10.8.0.254
- **DNS Servers:** Controlled by server configuration

#### Traffic Flow Control
```bash
# Prevent VPN clients from accessing server's local network
iptables -A FORWARD -s 10.8.0.0/24 -d 192.168.0.0/16 -j DROP
iptables -A FORWARD -s 10.8.0.0/24 -d 10.0.0.0/8 -j DROP
iptables -A FORWARD -s 10.8.0.0/24 -d 172.16.0.0/12 -j DROP
```

### DNS Security

#### DNS Configuration
```toml
# Server configuration
[routing]
dns_servers = ["1.1.1.1", "1.0.0.1"]  # Cloudflare DNS over HTTPS
# Alternative: ["8.8.8.8", "8.8.4.4"]  # Google Public DNS
```

#### DNS Leak Prevention
- **Force DNS through VPN:** All DNS queries routed through VPN tunnel
- **Block direct DNS:** Firewall rules prevent direct DNS to ISP servers
- **Monitor DNS leaks:** Regular testing with online tools

#### DNS over HTTPS (DoH) Configuration
```bash
# Server-side DNS over HTTPS proxy
apt install cloudflared
cloudflared proxy-dns --upstream https://1.1.1.1/dns-query --port 5300

# Update server configuration to use local DoH
dns_servers = ["127.0.0.1:5300"]
```

## System Security

### Server Hardening

#### Operating System Security
```bash
# Keep system updated
apt update && apt upgrade -y
apt install unattended-upgrades
dpkg-reconfigure unattended-upgrades

# Disable unnecessary services
systemctl disable cups bluetooth avahi-daemon

# Configure automatic security updates
echo 'Unattended-Upgrade::Automatic-Reboot "false";' >> /etc/apt/apt.conf.d/50unattended-upgrades
echo 'Unattended-Upgrade::Remove-Unused-Dependencies "true";' >> /etc/apt/apt.conf.d/50unattended-upgrades
```

#### SSH Security
```bash
# /etc/ssh/sshd_config
Port 2222                          # Non-standard port
PermitRootLogin no                  # Disable root login
PasswordAuthentication no           # Key-based auth only
PubkeyAuthentication yes
MaxAuthTries 3
ClientAliveInterval 300
ClientAliveCountMax 2

# Restart SSH service
systemctl restart sshd
```

#### File System Security
```bash
# Set proper permissions
chmod 700 /etc/tvpn
chmod 600 /etc/tvpn/certs/*
chmod 644 /etc/tvpn/config/*

# Set ownership
chown -R root:root /etc/tvpn
chown tvpn:tvpn /var/log/tvpn
```

### Client Security

#### Windows Security Configuration
```powershell
# Enable Windows Defender
Set-MpPreference -DisableRealtimeMonitoring $false

# Configure Windows Firewall
Set-NetFirewallProfile -All -Enabled True

# Disable unnecessary services
Set-Service -Name "RemoteRegistry" -StartupType Disabled
Set-Service -Name "Telnet" -StartupType Disabled
```

#### Certificate Store Security
```powershell
# Use machine certificate store for better security
certlm.msc  # For local machine certificates

# Set strong private key protection
# When importing, select "Strong private key protection"
```

## Monitoring and Logging

### Security Event Monitoring

#### Server-Side Logging
```bash
# Configure rsyslog for VPN events
echo '*.info /var/log/tvpn/security.log' >> /etc/rsyslog.d/tvpn.conf
systemctl restart rsyslog

# Monitor authentication events
tail -f /var/log/auth.log | grep strongswan

# Monitor connection events
journalctl -u strongswan -f
```

#### Log Analysis Scripts
```bash
#!/bin/bash
# security-monitor.sh

# Check for failed authentication attempts
FAILED_AUTH=$(grep "authentication failed" /var/log/auth.log | wc -l)
if [ $FAILED_AUTH -gt 5 ]; then
    echo "WARNING: $FAILED_AUTH failed authentication attempts detected"
fi

# Check for unusual connection patterns
CONNECTIONS=$(grep "CHILD_SA.*established" /var/log/daemon.log | tail -100)
echo "Recent connections:"
echo "$CONNECTIONS"

# Check certificate expiration
openssl x509 -in /etc/tvpn/certs/server.crt -noout -dates
```

#### Client-Side Monitoring
```powershell
# Monitor VPN events
Get-WinEvent -LogName "Application" | Where-Object {
    $_.ProviderName -like "*VPN*" -and $_.LevelDisplayName -eq "Error"
} | Select-Object TimeCreated, Id, LevelDisplayName, Message

# Monitor certificate events
Get-WinEvent -LogName "Application" | Where-Object {
    $_.Id -eq 1000 -and $_.ProviderName -eq "CertificateStore"
}
```

### Intrusion Detection

#### Basic IDS Setup
```bash
# Install fail2ban for basic protection
apt install fail2ban

# Configure fail2ban for SSH and VPN
cat > /etc/fail2ban/jail.local << 'EOF'
[sshd]
enabled = true
port = 2222
maxretry = 3
bantime = 3600

[strongswan]
enabled = true
filter = strongswan
logpath = /var/log/daemon.log
maxretry = 5
bantime = 3600
EOF

# Create strongswan filter
cat > /etc/fail2ban/filter.d/strongswan.conf << 'EOF'
[Definition]
failregex = .*authentication of .* failed.*
ignoreregex =
EOF

systemctl restart fail2ban
```

## Incident Response

### Security Incident Procedures

#### Suspected Compromise
1. **Immediate Actions:**
   ```bash
   # Disconnect all VPN clients
   ipsec down %any
   
   # Block all VPN traffic
   iptables -A INPUT -p udp --dport 500 -j DROP
   iptables -A INPUT -p udp --dport 4500 -j DROP
   ```

2. **Investigation:**
   ```bash
   # Collect logs
   tar czf security-logs-$(date +%Y%m%d).tar.gz /var/log/
   
   # Check for unauthorized certificates
   find /etc/tvpn/certs -name "*.crt" -exec openssl x509 -in {} -noout -subject \;
   
   # Review authentication logs
   grep -E "(authentication|certificate)" /var/log/daemon.log
   ```

3. **Recovery:**
   ```bash
   # Revoke compromised certificates
   openssl ca -revoke /etc/tvpn/certs/compromised-cert.crt
   
   # Generate new certificates
   ./scripts/generate-certs.sh --force
   
   # Update client certificates
   # Distribute new certificates to legitimate clients
   ```

#### Certificate Revocation
```bash
# Create certificate revocation list
openssl ca -gencrl -out /etc/tvpn/certs/crl.pem

# Configure strongSwan to check CRL
echo "crlcheckinterval=180" >> /etc/strongswan/ipsec.conf
```

## Compliance and Best Practices

### Security Auditing

#### Regular Security Audits
```bash
#!/bin/bash
# security-audit.sh

echo "=== TVPN Security Audit ==="
echo "Date: $(date)"
echo

# Check certificate expiration
echo "Certificate Expiration Status:"
for cert in /etc/tvpn/certs/*.crt; do
    if [ -f "$cert" ]; then
        echo "$(basename $cert): $(openssl x509 -in $cert -noout -enddate)"
    fi
done
echo

# Check permissions
echo "File Permissions:"
ls -la /etc/tvpn/certs/
echo

# Check running services
echo "Service Status:"
systemctl status strongswan tvpn-server --no-pager
echo

# Check firewall rules
echo "Firewall Status:"
iptables -L | grep -E "(500|4500|esp)"
echo

# Check logs for errors
echo "Recent Security Events:"
grep -E "(failed|error|denied)" /var/log/daemon.log | tail -5
```

#### Compliance Checklist
- [ ] Strong encryption algorithms (AES-256, SHA-256+)
- [ ] Certificate-based authentication
- [ ] Regular certificate rotation
- [ ] Comprehensive logging
- [ ] Firewall protection
- [ ] System hardening
- [ ] Regular security updates
- [ ] Incident response procedures
- [ ] Access control and monitoring
- [ ] Data protection measures

### Privacy Considerations

#### Data Minimization
- **No traffic logging:** Server doesn't log user traffic content
- **Minimal metadata:** Only connection times and data volumes logged
- **No user tracking:** No persistent user identifiers beyond certificates

#### Data Protection
```bash
# Encrypt log files
gpg --cipher-algo AES256 --compress-algo 1 --symmetric --output /var/log/tvpn/security.log.gpg /var/log/tvpn/security.log

# Secure log rotation
echo '/var/log/tvpn/*.log {
    daily
    missingok
    rotate 7
    compress
    delaycompress
    notifempty
    copytruncate
    postrotate
        # Encrypt old logs
        find /var/log/tvpn -name "*.log.1" -exec gpg --cipher-algo AES256 --symmetric {} \; -exec rm {} \;
    endscript
}' > /etc/logrotate.d/tvpn
```

## Security Maintenance

### Regular Tasks

#### Daily
- Monitor system logs for security events
- Check VPN service status
- Verify certificate validity

#### Weekly
- Review firewall logs
- Update system packages
- Check for security advisories

#### Monthly
- Full security audit
- Certificate expiration review
- Performance and security metrics analysis

#### Quarterly
- Penetration testing
- Security configuration review
- Incident response plan testing

### Automation Scripts

#### Security Monitoring Script
```bash
#!/bin/bash
# daily-security-check.sh

# Check for failed authentication attempts
FAILED_AUTH=$(grep "$(date +%Y-%m-%d)" /var/log/auth.log | grep "authentication failed" | wc -l)
if [ $FAILED_AUTH -gt 0 ]; then
    echo "ALERT: $FAILED_AUTH failed authentication attempts today" | mail -s "TVPN Security Alert" admin@example.com
fi

# Check certificate expiration (30 days warning)
CERT_EXPIRY=$(openssl x509 -in /etc/tvpn/certs/server.crt -noout -checkend 2592000)
if [ $? -ne 0 ]; then
    echo "WARNING: Server certificate expires within 30 days" | mail -s "TVPN Certificate Warning" admin@example.com
fi

# Check service status
if ! systemctl is-active --quiet strongswan; then
    echo "CRITICAL: strongSwan service is not running" | mail -s "TVPN Service Alert" admin@example.com
fi
```

This security guide provides comprehensive protection for your TVPN installation. Regular review and updates of these security measures are essential for maintaining a secure VPN environment.
