//! Packet forwarding module for TVPN server
//!
//! Handles injection of decrypted IP packets into the network stack
//! and routing them to their actual destinations

use std::net::Ipv4Addr;
use std::net::SocketAddr;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Packet forwarder that injects IP packets into the network stack
pub struct PacketForwarder {
    /// Whether we have root/admin privileges for packet injection
    has_privileges: bool,
    /// Maps client IP addresses to their tunnel addresses for return traffic
    client_routes: Arc<Mutex<HashMap<Ipv4Addr, SocketAddr>>>,
}

impl PacketForwarder {
    /// Create a new packet forwarder
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let has_privileges = Self::check_privileges();

        if !has_privileges {
            println!("⚠️  Warning: No root/admin privileges detected");
            println!("   Packet forwarding will be simulated only");
        } else {
            println!("✓ Administrative privileges detected");
            println!("✓ Real packet forwarding enabled");
        }

        Ok(Self { 
            has_privileges,
            client_routes: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Check if we have the necessary privileges for packet injection
    fn check_privileges() -> bool {
        // On Linux, check if running as root
        #[cfg(unix)]
        {
            unsafe { libc::getuid() == 0 }
        }

        // When compiling on Windows (for development), assume no privileges
        #[cfg(windows)]
        {
            false
        }

        // Fallback for other systems
        #[cfg(not(any(windows, unix)))]
        false
    }

    /// Register a client for return traffic routing
    /// 
    /// Maps the client's real IP (from packet headers) to their tunnel address.
    /// This enables routing return traffic back to the correct client.
    /// 
    /// # Arguments
    /// * `client_ip` - The client's real IP address (source IP from their packets)
    /// * `tunnel_addr` - The client's UDP tunnel address (where to send encrypted returns)
    /// 
    /// # Example
    /// When client 192.168.1.100:12345 sends a packet with source IP 192.168.1.100,
    /// we register: 192.168.1.100 → 192.168.1.100:12345
    /// 
    /// Later, when internet responds to 192.168.1.100, we know to route it back
    /// to the tunnel address 192.168.1.100:12345
    pub fn register_client(&self, client_ip: Ipv4Addr, tunnel_addr: SocketAddr) {
        let mut routes = self.client_routes.lock().unwrap();
        routes.insert(client_ip, tunnel_addr);
        println!("📝 Registered client route: {} → {}", client_ip, tunnel_addr);
        println!("   Return traffic for {} will be sent to tunnel {}", client_ip, tunnel_addr);
    }

    /// Get shared reference to client routes for return traffic capture
    pub fn get_client_routes(&self) -> Arc<Mutex<HashMap<Ipv4Addr, SocketAddr>>> {
        Arc::clone(&self.client_routes)
    }

    /// Forward an IP packet to its destination
    /// 
    /// This function injects the decrypted IP packet into the Linux network stack.
    /// The packet retains its original source IP (client's real IP) and destination IP.
    /// 
    /// # How Linux NAT Makes This Work:
    /// 1. We inject: 192.168.1.100 → 8.8.8.8 (original client packet)
    /// 2. Linux NAT: 4.190.168.64 → 8.8.8.8 (automatic outbound translation + conntrack entry)
    /// 3. Internet responds: 8.8.8.8 → 4.190.168.64 (to server's public IP)
    /// 4. Linux NAT: 8.8.8.8 → 192.168.1.100 (automatic return translation via conntrack)
    /// 5. Our BPF filter captures: dst host 192.168.1.100 (Linux delivered with original client IP)
    /// 
    /// The key insight: Linux connection tracking automatically handles the NAT reversal,
    /// so return traffic arrives with the original client IP as the destination.
    pub fn forward_packet(&self, ip_packet: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
        // Parse the IP header to get destination info
        let packet_info = self.parse_ip_packet(ip_packet)?;

        println!(
            "  🚀 Forwarding {} -> {} ({})",
            packet_info.src_ip, packet_info.dst_ip, packet_info.protocol
        );

        if self.has_privileges {
            // Real packet forwarding
            self.inject_packet(ip_packet, &packet_info)
        } else {
            // Simulated forwarding (for testing without admin rights)
            self.simulate_forwarding(&packet_info)
        }
    }

    /// Parse IP packet header to extract routing information
    fn parse_ip_packet(&self, ip_packet: &[u8]) -> Result<PacketInfo, Box<dyn std::error::Error>> {
        if ip_packet.len() < 20 {
            return Err("IP packet too small".into());
        }

        // Extract IP header fields
        let version = (ip_packet[0] >> 4) & 0x0F;
        if version != 4 {
            return Err(format!("Unsupported IP version: {}", version).into());
        }

        let protocol = ip_packet[9];
        let src_ip = Ipv4Addr::new(ip_packet[12], ip_packet[13], ip_packet[14], ip_packet[15]);
        let dst_ip = Ipv4Addr::new(ip_packet[16], ip_packet[17], ip_packet[18], ip_packet[19]);

        let protocol_name = match protocol {
            1 => "ICMP",
            6 => "TCP",
            17 => "UDP",
            _ => "Other",
        };

        Ok(PacketInfo {
            src_ip,
            dst_ip,
            protocol,
            protocol_name,
            packet_size: ip_packet.len(),
        })
    }

    /// Actually inject the packet into the network stack (requires privileges)
    fn inject_packet(
        &self,
        ip_packet: &[u8],
        info: &PacketInfo,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Server runs exclusively on Linux - use raw socket injection
        self.inject_via_raw_socket(ip_packet, info)
    }

    /// Inject packet via raw socket (Linux)
    #[allow(unused_variables)] // ip_packet only used on Unix systems
    fn inject_via_raw_socket(
        &self,
        ip_packet: &[u8],
        info: &PacketInfo,
    ) -> Result<(), Box<dyn std::error::Error>> {
        println!("  🐧 [Linux] Injecting packet via raw socket");

        // Check if we have enough privileges for raw socket operations (Linux only)
        #[cfg(unix)]
        {
            if unsafe { libc::geteuid() } != 0 {
                return Err("Raw socket injection requires root privileges".into());
            }

            // Create raw IP socket
            let sockfd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_RAW, libc::IPPROTO_RAW) };
            if sockfd < 0 {
                let errno = unsafe { *libc::__errno_location() };
                return Err(format!("Failed to create raw socket (errno: {})", errno).into());
            }

            // Set IP_HDRINCL option to include IP header in packet
            let opt_val: libc::c_int = 1;
            let result = unsafe {
                libc::setsockopt(
                    sockfd,
                    libc::IPPROTO_IP,
                    libc::IP_HDRINCL,
                    &opt_val as *const _ as *const libc::c_void,
                    std::mem::size_of::<libc::c_int>() as libc::socklen_t,
                )
            };
            
            if result < 0 {
                let errno = unsafe { *libc::__errno_location() };
                unsafe { libc::close(sockfd); }
                return Err(format!("Failed to set IP_HDRINCL option (errno: {})", errno).into());
            }

            // Create destination sockaddr_in structure
            let mut dest_addr: libc::sockaddr_in = unsafe { std::mem::zeroed() };
            dest_addr.sin_family = libc::AF_INET as libc::sa_family_t;
            dest_addr.sin_port = 0; // Not used for raw sockets
            dest_addr.sin_addr.s_addr = u32::from(info.dst_ip).to_be();

            // Send the packet
            let bytes_sent = unsafe {
                libc::sendto(
                    sockfd,
                    ip_packet.as_ptr() as *const libc::c_void,
                    ip_packet.len(),
                    0,
                    &dest_addr as *const _ as *const libc::sockaddr,
                    std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t,
                )
            };

            // Close socket
            unsafe { libc::close(sockfd); }
            
            if bytes_sent < 0 {
                let errno = unsafe { *libc::__errno_location() };
                return Err(format!("Failed to send packet via raw socket (errno: {})", errno).into());
            }

            if bytes_sent as usize != ip_packet.len() {
                return Err(format!(
                    "Partial packet send: {} of {} bytes sent", 
                    bytes_sent, 
                    ip_packet.len()
                ).into());
            }

            println!("  ✅ Raw packet injected: {} bytes sent", bytes_sent);
        }

        println!("     Route: {} -> {} ({})", info.src_ip, info.dst_ip, info.protocol_name);

        Ok(())
    }

    /// Simulate packet forwarding for testing purposes
    fn simulate_forwarding(&self, info: &PacketInfo) -> Result<(), Box<dyn std::error::Error>> {
        println!("  🎭 [SIMULATION] Packet would be forwarded:");
        println!("     Route: {} -> {}", info.src_ip, info.dst_ip);
        println!("     Protocol: {} ({})", info.protocol_name, info.protocol);
        println!("     Size: {} bytes", info.packet_size);

        // Simulate network delay
        std::thread::sleep(std::time::Duration::from_millis(1));

        println!("  ✅ [SIMULATION] Packet forwarded successfully");
        Ok(())
    }
}

/// Information parsed from an IP packet header
#[derive(Debug)]
struct PacketInfo {
    src_ip: Ipv4Addr,
    dst_ip: Ipv4Addr,
    protocol: u8,
    protocol_name: &'static str,
    packet_size: usize,
}
