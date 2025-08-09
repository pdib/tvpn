# TVPN Frequently Asked Questions (FAQ)

This document answers common questions about TVPN custom UDP tunnel implementation, installation, usage, troubleshooting, and security.

## General Questions

### What is TVPN?

**Q:** What does TVPN stand for and what does it do?

**A:** TVPN stands for "Tiny VPN." It's a **learning-focused VPN implementation** written in Rust that demonstrates how VPN protocols work internally. Phase 1 implements a simple encrypted UDP tunnel between a Windows client and Linux server to help you understand VPN fundamentals by writing actual protocol code.

### How is TVPN different from production VPN software?

**Q:** Why would I use TVPN instead of OpenVPN, WireGuard, or commercial services?

**A:** TVPN is **primarily educational** and offers different benefits:

**TVPN Advantages:**
- **Learning Experience:** Understand VPN protocols by implementing them
- **Complete Source Code:** See exactly how tunneling and encryption work
- **Customizable:** Modify the code to experiment with different approaches
- **No Black Box:** Every aspect of the implementation is transparent
- **Protocol Understanding:** Learn UDP tunneling, packet capture, and encryption

**Production VPN Advantages:**
- **Battle-tested Security:** Years of security auditing and hardening
- **Performance Optimization:** Highly optimized for speed and efficiency
- **Feature Complete:** Advanced features like split tunneling, kill switch
- **Wide Platform Support:** Support for mobile, routers, and other platforms
- **Professional Support:** Documentation, community, and enterprise support

**Use TVPN for:** Learning, experimentation, understanding VPN internals
**Use Production VPNs for:** Daily privacy protection, production environments

### What are the system requirements?

**Q:** What do I need to run TVPN?

**A:** 
**Client (Windows):**
- Windows 10 or 11 (64-bit)
- **Administrator privileges** (required for packet capture)
- 2 GB RAM minimum
- 500 MB disk space for Rust toolchain
- Npcap driver for packet capture
- Internet connection

**Server (Linux):**
- Ubuntu 20.04+ or Debian 11+ (recommended)
- 1 GB RAM minimum (2 GB recommended) 
- 10 GB disk space
- **Public IP address**
- Root or sudo access
- Rust toolchain

## Phase 1 Implementation

### What does Phase 1 actually do?

**Q:** What functionality is included in the current Phase 1 implementation?

**A:** Phase 1 provides a **basic encrypted UDP tunnel** with these features:
- **Windows Client:** Captures packets using Npcap, encrypts them, sends via UDP
- **Linux Server:** Receives encrypted packets, decrypts them, forwards to internet
- **Encryption:** AES-GCM-256 with pre-shared keys
- **Protocol:** Custom UDP-based tunnel protocol
- **Traffic Flow:** Outbound traffic only (basic implementation)

**Phase 1 Limitations:**
- Pre-shared key authentication (not ideal for production)
- No perfect forward secrecy
- Basic packet capture (not system-wide routing)
- Limited error handling and recovery
- No advanced features (kill switch, DNS handling, etc.)

### How is this different from a "real" VPN?

**Q:** How does TVPN Phase 1 compare to production VPN implementations?

**A:** **Key Differences:**

**Traffic Handling:**
- **TVPN Phase 1:** Captures specific packets, tunnels them
- **Production VPN:** Routes all system traffic through tunnel interface

**Security:**
- **TVPN Phase 1:** Basic pre-shared key, no key exchange
- **Production VPN:** Advanced key exchange, perfect forward secrecy, certificates

**Integration:**
- **TVPN Phase 1:** Application-level packet capture
- **Production VPN:** System-level network interface (TUN/TAP)

**Features:**
- **TVPN Phase 1:** Basic tunneling only
- **Production VPN:** Kill switch, DNS handling, auto-reconnect, split tunneling

**Purpose:**
- **TVPN Phase 1:** Educational demonstration of VPN concepts
- **Production VPN:** Complete privacy and security solution

## Installation and Setup

### Do I need to know Rust to use TVPN?

**Q:** I'm not familiar with Rust. Can I still set up and use TVPN?

**A:** **For basic usage:** You don't need to know Rust. The setup scripts automate building and installation.

**For learning/modification:** Basic Rust knowledge is helpful. TVPN is designed to be educational, so the code is well-commented and structured for learning.

**Setup Process:**
1. Install Rust toolchain (automated by scripts)
2. Clone repository and run build scripts
3. Configure server and client (edit TOML files)
4. Start server and client binaries

The documentation provides step-by-step instructions with exact commands.

### Do I need to know Linux to set up the server?

**Q:** I'm not familiar with Linux. Can I still set up the TVPN server?

**A:** Basic Linux knowledge is helpful but not required. You'll need to:
- Connect to your server via SSH
- Run the provided setup scripts  
- Edit configuration files
- Start/stop services

The setup is simpler than production VPNs since it's a single Rust binary with minimal dependencies.

### Can I use any VPS provider?

**Q:** Which VPS providers work with TVPN?

**A:** TVPN works with any VPS provider that offers:
- Linux VPS (Ubuntu/Debian preferred)
- Public IP address
- Root access
- Open firewall ports (UDP 500, 4500)

Popular providers include:
- DigitalOcean
- Linode
- Vultr
- AWS EC2
- Google Cloud Platform
- Microsoft Azure

### How much does it cost to run?

**Q:** What are the ongoing costs?

**A:** Costs depend on your VPS provider and usage:
- **Basic VPS:** $5-10/month (DigitalOcean, Linode)
- **Bandwidth:** Usually included up to 1TB/month
- **Additional Bandwidth:** $0.01-0.02 per GB

For typical personal use (browsing, streaming), a $5/month VPS is sufficient.

### Can I install TVPN on my home server?

**Q:** Can I run the server on my home computer instead of a VPS?

**A:** Technically yes, but it's not recommended because:
- **No IP Address Change:** Traffic still originates from your home IP
- **Dynamic IP Issues:** Most home connections have changing IP addresses
- **Port Forwarding Required:** Complex router configuration needed
- **Security Risks:** Exposing your home network to the internet
- **Reliability Issues:** Home internet may be less stable

A VPS is the recommended approach for security and reliability.

## Configuration and Usage

### Why does TVPN use the Windows built-in VPN client?

**Q:** Why not create a custom VPN client application?

**A:** Using Windows' built-in VPN client offers several advantages:
- **Security:** Microsoft-maintained, well-tested implementation
- **Reliability:** Extensive testing and compatibility
- **Simplicity:** No custom software to maintain
- **Integration:** Works with Windows networking stack
- **Standards Compliance:** Proper IKEv2/IPsec implementation

The TVPN client tools focus on configuration and management rather than reinventing VPN protocols.

### Can I connect multiple devices?

**Q:** Can I use TVPN on my phone, tablet, or other computers?

**A:** The current version is designed for single-client use. However, you can:
- **Generate additional client certificates** for other devices
- **Configure each device separately** with its own certificate
- **Use any IKEv2-compatible client** (iOS, Android, macOS, Linux)

For multiple devices, you'll need to modify the server configuration to allow multiple simultaneous connections.

### Can I choose different server locations?

**Q:** Can I have servers in different countries/regions?

**A:** Yes! You can:
- **Deploy multiple TVPN servers** in different locations
- **Configure multiple VPN connections** on your Windows client
- **Switch between servers** as needed

Each server needs its own VPS and separate certificate setup.

### Does TVPN work with streaming services?

**Q:** Can I use TVPN to access region-locked content?

**A:** It depends on several factors:
- **Server Location:** Must be in the target region
- **Detection:** Some streaming services detect and block VPN traffic
- **Performance:** Streaming requires good bandwidth and low latency

TVPN may work better than commercial VPNs for this purpose because:
- You're not sharing IP addresses with other users
- Less likely to be on streaming service blocklists
- Can choose server location specifically for this purpose

## Troubleshooting

### The VPN connects but I have no internet access

**Q:** Windows shows "Connected" but I can't browse the internet. What's wrong?

**A:** This usually indicates a routing or DNS issue:

1. **Check DNS:**
   ```powershell
   nslookup google.com
   ipconfig /flushdns
   ```

2. **Check routing:**
   ```powershell
   route print | findstr "0.0.0.0"
   ```

3. **Test VPN gateway:**
   ```powershell
   ping 10.8.0.1
   ```

4. **Reset network:**
   ```powershell
   .\target\release\tvpn-client.exe reset-network
   ```

See the [Troubleshooting Guide](troubleshooting.md) for detailed solutions.

### Connection fails with "Error 809"

**Q:** I get "Error 809: The network connection between your computer and the VPN server could not be established"

**A:** This error typically indicates:
- **Firewall blocking:** Check Windows Firewall and router firewall
- **NAT issues:** May need NAT-T (should work automatically)
- **Certificate problems:** Verify certificates are properly installed

Try:
```powershell
# Test connectivity to server
Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 500
Test-NetConnection -ComputerName YOUR_SERVER_IP -Port 4500

# Verify certificates
.\target\release\tvpn-client.exe list-certs
```

### How do I know if my VPN is working?

**Q:** How can I verify that my traffic is actually going through the VPN?

**A:** Several ways to test:

1. **Check IP address:**
   - Visit [whatismyipaddress.com](https://whatismyipaddress.com)
   - Should show your server's IP, not your real IP

2. **Command line check:**
   ```powershell
   Invoke-WebRequest -Uri "https://ipinfo.io/ip" -UseBasicParsing
   ```

3. **DNS leak test:**
   - Visit [dnsleaktest.com](https://dnsleaktest.com)
   - Should show your server's location for DNS servers

4. **Traceroute test:**
   ```powershell
   tracert google.com
   # First hop should be your VPN gateway (10.8.0.1)
   ```

### Why is my internet speed slower with VPN?

**Q:** My internet is much slower when connected to TVPN. Is this normal?

**A:** Some speed reduction is normal due to:
- **Encryption overhead:** 5-20% speed reduction typical
- **Distance to server:** Longer routes increase latency
- **Server performance:** VPS specifications affect speed
- **Network congestion:** Server's internet connection quality

To optimize speed:
1. **Choose closer servers:** Reduce geographic distance
2. **Upgrade VPS:** More CPU/bandwidth helps
3. **Check server load:** Monitor CPU and network usage
4. **Optimize MTU:** May help with packet efficiency

Typical expectations:
- **Good:** 10-20% speed reduction
- **Acceptable:** 20-40% speed reduction
- **Poor:** 50%+ speed reduction (investigate issues)

## Security

### How secure is TVPN?

**Q:** Is TVPN as secure as commercial VPN services?

**A:** TVPN's security is comparable to commercial services:

**Strengths:**
- **Strong encryption:** AES-256, SHA-256
- **Certificate authentication:** No shared passwords
- **Perfect Forward Secrecy:** Session keys not compromised if long-term keys are
- **No third-party logging:** You control all logging
- **Open source:** Code can be audited

**Considerations:**
- **Self-managed:** Security depends on your configuration
- **Single point of failure:** One server vs. commercial VPN networks
- **Maintenance required:** You must keep system updated

Overall, when properly configured and maintained, TVPN provides excellent security.

### Should I trust my VPS provider?

**Q:** Can my VPS provider see my traffic?

**A:** VPS providers have different levels of access:

**What they CAN see:**
- **Encrypted traffic volumes:** How much data you transfer
- **Connection metadata:** When you connect/disconnect
- **Traffic patterns:** Timing and volume patterns

**What they CANNOT see:**
- **Traffic content:** All traffic is encrypted
- **Websites you visit:** Hidden by encryption
- **Your real IP:** Only see VPN server traffic

**Risk mitigation:**
- **Choose reputable providers:** Better privacy policies
- **Read terms of service:** Understand data handling
- **Consider jurisdiction:** Some countries have better privacy laws
- **Use additional encryption:** HTTPS, end-to-end encryption

### What happens if someone gets my client certificate?

**Q:** If my client certificate is stolen, what can an attacker do?

**A:** With your client certificate, an attacker could:
- **Connect to your VPN server:** Appear as you
- **Use your bandwidth:** Consume your VPS resources
- **Access same external IP:** Activities might be attributed to you

**Protection measures:**
1. **Revoke compromised certificate:**
   ```bash
   # On server
   sudo /usr/local/bin/tvpn-server revoke-cert --cert client.crt
   ```

2. **Generate new certificate:**
   ```bash
   sudo /usr/local/bin/tvpn-server generate-client-cert --name new-client
   ```

3. **Monitor access logs:**
   ```bash
   # Check for unauthorized connections
   grep "authentication" /var/log/daemon.log
   ```

4. **Protect certificates:**
   - Use strong Windows account password
   - Enable BitLocker disk encryption
   - Regular malware scans

### Should I enable the kill switch?

**Q:** What is the kill switch and should I use it?

**A:** The kill switch blocks all internet traffic when VPN is disconnected, preventing data leaks.

**Enable if:**
- Maximum security is required
- You handle sensitive information
- You're on untrusted networks
- You want to prevent accidental exposure

**Disable if:**
- You need internet access when VPN is down
- You frequently toggle VPN on/off
- You have reliable internet and rarely lose VPN connection

**Usage:**
```powershell
# Enable kill switch
.\target\release\tvpn-client.exe configure-killswitch --enable

# Disable when needed
.\target\release\tvpn-client.exe configure-killswitch --disable
```

## Maintenance and Updates

### How often should I update TVPN?

**Q:** How do I keep TVPN updated and secure?

**A:** Regular maintenance schedule:

**Weekly:**
- Check server system updates
- Monitor VPN logs for issues
- Verify connection functionality

**Monthly:**
- Update TVPN client tools
- Review security logs
- Test backup procedures

**Quarterly:**
- Full security audit
- Certificate expiration review
- Performance optimization

**Annually:**
- Renew certificates
- Review security configuration
- Update documentation

### Do certificates expire?

**Q:** How long do certificates last and what happens when they expire?

**A:** Certificate lifespans:
- **CA Certificate:** 10 years
- **Server Certificate:** 2 years  
- **Client Certificate:** 1 year

**Before expiration:**
- Set calendar reminders
- Generate new certificates
- Distribute to clients
- Test new certificates

**If certificates expire:**
- VPN connections will fail
- Must generate new certificates
- Reinstall on all clients

**Check expiration:**
```powershell
# Check certificate expiration
.\target\release\tvpn-client.exe list-certs --show-expiry
```

### Can I backup my TVPN configuration?

**Q:** How do I backup my TVPN setup?

**A:** Backup these components:

**Server backup:**
```bash
# Create backup directory
mkdir /backup/tvpn-$(date +%Y%m%d)

# Backup certificates
cp -r /etc/tvpn/certs /backup/tvpn-$(date +%Y%m%d)/

# Backup configuration
cp -r /etc/tvpn/config /backup/tvpn-$(date +%Y%m%d)/

# Backup strongSwan config
cp /etc/strongswan/ipsec.conf /backup/tvpn-$(date +%Y%m%d)/
cp /etc/strongswan/ipsec.secrets /backup/tvpn-$(date +%Y%m%d)/

# Create archive
tar czf tvpn-backup-$(date +%Y%m%d).tar.gz /backup/tvpn-$(date +%Y%m%d)
```

**Client backup:**
```powershell
# Export certificates
.\target\release\tvpn-client.exe export-certs --output "tvpn-client-backup.p12"

# Backup configuration
mkdir C:\TVPN\Backup
copy "target\release\tvpn-client.exe" "C:\TVPN\Backup\"
# Backup any custom scripts or configurations
```

## Performance and Optimization

### Can I improve VPN performance?

**Q:** My VPN works but seems slow. How can I optimize it?

**A:** Several optimization strategies:

**Server optimization:**
```bash
# Increase server specifications
# - More CPU cores
# - More RAM
# - Better network connection

# Optimize network settings
echo 'net.core.rmem_max = 268435456' >> /etc/sysctl.conf
echo 'net.core.wmem_max = 268435456' >> /etc/sysctl.conf
sysctl -p
```

**Client optimization:**
```powershell
# Optimize MTU size
netsh interface ipv4 set subinterface "TVPN" mtu=1436 store=persistent

# Use faster DNS servers
.\target\release\tvpn-client.exe configure-dns --servers "1.1.1.1,1.0.0.1"
```

**Choose optimal server location:**
- Geographically closer = lower latency
- Better network infrastructure = higher bandwidth
- Less network congestion = more consistent speeds

### How much bandwidth will I use?

**Q:** How much data does the VPN server transfer?

**A:** VPN data usage equals your internet usage plus overhead:

**Encryption overhead:** ~5-10% additional data
**Example:** 100 GB real usage = ~105-110 GB VPN traffic

**Monitor usage:**
```bash
# Check server bandwidth usage
vnstat -i eth0

# Monitor current traffic
iftop -i eth0
```

Most VPS providers include 1TB+ monthly bandwidth, sufficient for typical use.

## Troubleshooting Specific Environments

### Does TVPN work on corporate networks?

**Q:** Can I use TVPN from my office network?

**A:** It depends on corporate firewall policies:

**May work if:**
- UDP ports 500 and 4500 are allowed
- No deep packet inspection blocking VPN protocols
- No policy against personal VPN use

**May not work if:**
- VPN protocols are blocked
- Only specific ports (80, 443) are allowed
- Corporate policy prohibits VPN use

**Workarounds:**
- Use port 443 (HTTPS) for VPN traffic
- Try from guest network if available
- Use mobile hotspot as alternative

**Important:** Check your company's IT policy before using VPN on corporate networks.

### Can I use TVPN on public Wi-Fi?

**Q:** Is TVPN safe to use on public Wi-Fi?

**A:** Yes, this is one of the best use cases for TVPN:

**Benefits on public Wi-Fi:**
- **Encrypts all traffic:** Protects from Wi-Fi eavesdropping
- **Hides browsing activity:** From other users and hotspot operator
- **Prevents man-in-the-middle attacks:** Through secure authentication
- **Bypasses captive portals:** Sometimes works around restrictions

**Best practices:**
1. **Connect to VPN immediately** after joining Wi-Fi
2. **Verify VPN connection** before browsing
3. **Use HTTPS websites** when possible (double encryption)
4. **Avoid sensitive activities** like banking even with VPN

## Getting Help

### Where can I get support?

**Q:** I'm having issues that aren't covered in the documentation. Where can I get help?

**A:** Since TVPN is a personal project:

1. **Read all documentation:**
   - [Installation Guide](installation.md)
   - [Troubleshooting Guide](troubleshooting.md)
   - [User Guide](user-guide.md)

2. **Use diagnostic tools:**
   ```powershell
   .\target\release\tvpn-client.exe diagnose --output diagnostic.txt
   ```

3. **Check logs:**
   - Windows Event Viewer
   - Server logs (`/var/log/daemon.log`)
   - VPN connection logs

4. **Online resources:**
   - strongSwan documentation
   - Windows VPN troubleshooting guides
   - Linux networking guides

5. **Community forums:**
   - Reddit (/r/VPN, /r/networking)
   - Stack Overflow
   - strongSwan user forums

### Can I contribute to TVPN development?

**Q:** Can I help improve TVPN or add features?

**A:** As a personal project, you can:

**Fork and modify:**
- Create your own version
- Add features you need
- Share improvements with others

**Contribute ideas:**
- Document issues and solutions
- Share optimization techniques
- Create additional tools and scripts

**Common improvements:**
- Web-based management interface
- Mobile app integration
- Multi-user support
- Advanced routing features
- Monitoring and alerting systems

Remember to maintain security and simplicity when adding features.

---

This FAQ covers the most common questions about TVPN. For specific technical issues, refer to the [Troubleshooting Guide](troubleshooting.md) or consult the detailed documentation for your specific topic.
