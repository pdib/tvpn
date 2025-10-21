//! Packet forwarding module for TVPN server
//!
//! Handles proxying of decrypted IP packets through proper socket connections
//! to maintain connection state and work correctly with Linux NAT

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Connection information for active proxied connections
#[derive(Debug, Clone)]
struct ConnectionInfo {
    client_ip: Ipv4Addr,
    dest_addr: SocketAddr,
    protocol: u8,
    tunnel_addr: SocketAddr, // Where to send return data
}

/// Active TCP connection proxy
struct TcpProxy {
    connection: TcpStream,
    info: ConnectionInfo,
}

/// Active UDP connection proxy  
struct UdpProxy {
    socket: UdpSocket,
    info: ConnectionInfo,
}

/// Packet forwarder that proxies connections to maintain proper state
pub struct PacketForwarder {
    /// Whether we have root/admin privileges for socket binding
    has_privileges: bool,
    /// Maps client IP addresses to their tunnel addresses for return traffic
    client_routes: Arc<Mutex<HashMap<Ipv4Addr, SocketAddr>>>,
    /// Active TCP connections being proxied
    tcp_connections: Arc<Mutex<HashMap<String, TcpProxy>>>,
    /// Active UDP connections being proxied  
    udp_connections: Arc<Mutex<HashMap<String, UdpProxy>>>,
}

impl PacketForwarder {
    /// Create a new packet forwarder
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let has_privileges = Self::check_privileges();

        if !has_privileges {
            println!("⚠️  Warning: No root/admin privileges detected");
            println!("   Socket binding to client IPs may fail");
        } else {
            println!("✓ Administrative privileges detected");
            println!("✓ Socket binding to client IPs enabled");
        }

        Ok(Self {
            has_privileges,
            client_routes: Arc::new(Mutex::new(HashMap::new())),
            tcp_connections: Arc::new(Mutex::new(HashMap::new())),
            udp_connections: Arc::new(Mutex::new(HashMap::new())),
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
        println!(
            "📝 Registered client route: {} → {}",
            client_ip, tunnel_addr
        );
        println!(
            "   Return traffic for {} will be sent to tunnel {}",
            client_ip, tunnel_addr
        );
    }

    /// Get shared reference to client routes for return traffic capture
    pub fn get_client_routes(&self) -> Arc<Mutex<HashMap<Ipv4Addr, SocketAddr>>> {
        Arc::clone(&self.client_routes)
    }

    /// Forward an IP packet to its destination using proper socket connections
    ///
    /// NEW APPROACH: Connection-based proxying instead of raw packet injection
    ///
    /// How this works:
    /// 1. Parse the IP packet to extract protocol, destination, and payload
    /// 2. Create a socket connection bound to the client's IP address
    /// 3. Connect to the destination and send the payload data
    /// 4. Proxy response data back to the client via the tunnel
    /// 5. Maintain connection state for the full session lifecycle
    ///
    /// This approach:
    /// - Maintains proper TCP connection state
    /// - Works correctly with Linux NAT and connection tracking
    /// - Handles bidirectional data flow properly
    /// - Supports both TCP and UDP protocols
    pub fn forward_packet(
        &self,
        ip_packet: &[u8],
        tunnel_addr: SocketAddr,
        interface_ip: &Ipv4Addr,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Parse the IP header to get connection info
        let packet_info = self.parse_ip_packet(ip_packet)?;

        println!(
            "🔄 Proxying connection {} -> {} ({}) via tunnel {}",
            packet_info.src_ip, packet_info.dst_ip, packet_info.protocol_name, tunnel_addr
        );

        match packet_info.protocol {
            6 => self.handle_tcp_packet(&packet_info, ip_packet, tunnel_addr, &interface_ip),
            17 => self.handle_udp_packet(&packet_info, ip_packet, tunnel_addr),
            _ => {
                println!(
                    "⚠️  Unsupported protocol: {} ({})",
                    packet_info.protocol_name, packet_info.protocol
                );
                Ok(())
            }
        }
    }

    /// Handle TCP packet by establishing a proper TCP connection
    fn handle_tcp_packet(
        &self,
        packet_info: &PacketInfo,
        ip_packet: &[u8],
        tunnel_addr: SocketAddr,
        interface_ip: &Ipv4Addr,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Extract TCP header and payload
        let tcp_header = &ip_packet[20..]; // Skip IP header
        if tcp_header.len() < 20 {
            return Err("TCP packet too small".into());
        }

        println!(
            "🔗 Tunnel established: {} -> {}",
            packet_info.src_ip, interface_ip
        );

        let dest_port = u16::from_be_bytes([tcp_header[2], tcp_header[3]]);
        let dest_addr = SocketAddr::new(packet_info.dst_ip.into(), dest_port);

        // Create connection key for tracking
        let conn_key = format!(
            "{}:{}->{}",
            packet_info.src_ip, packet_info.src_port, dest_addr
        );

        // Check if we already have this connection
        {
            let connections = self.tcp_connections.lock().unwrap();
            if connections.contains_key(&conn_key) {
                println!("📡 Using existing TCP connection: {}", conn_key);
                // TODO: Send data on existing connection
                return Ok(());
            }
        }

        println!("🔗 Establishing new TCP connection: {}", conn_key);

        self.inject_via_raw_socket(ip_packet, &packet_info, interface_ip)
        //self.create_tcp_proxy(packet_info, dest_addr, tunnel_addr, conn_key)
    }

    /// Handle UDP packet by creating/reusing a UDP socket
    fn handle_udp_packet(
        &self,
        packet_info: &PacketInfo,
        ip_packet: &[u8],
        tunnel_addr: SocketAddr,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Extract UDP header and payload
        let udp_header = &ip_packet[20..]; // Skip IP header
        if udp_header.len() < 8 {
            return Err("UDP packet too small".into());
        }

        let dest_port = u16::from_be_bytes([udp_header[2], udp_header[3]]);
        let dest_addr = SocketAddr::new(packet_info.dst_ip.into(), dest_port);
        let payload = &udp_header[8..]; // Skip UDP header

        println!(
            "� Forwarding UDP packet: {} bytes to {}",
            payload.len(),
            dest_addr
        );

        self.create_udp_proxy(packet_info, dest_addr, tunnel_addr, payload)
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

        // Extract source port based on protocol
        let src_port = if ip_packet.len() > 20 {
            match protocol {
                6 | 17 => {
                    // TCP or UDP
                    if ip_packet.len() >= 24 {
                        u16::from_be_bytes([ip_packet[20], ip_packet[21]])
                    } else {
                        0
                    }
                }
                _ => 0, // ICMP, etc. don't have ports
            }
        } else {
            0
        };

        let protocol_name = match protocol {
            1 => "ICMP",
            6 => "TCP",
            17 => "UDP",
            _ => "Other",
        };

        Ok(PacketInfo {
            src_ip,
            dst_ip,
            src_port,
            protocol,
            protocol_name,
            packet_size: ip_packet.len(),
        })
    }

    #[allow(unused_variables)] // ip_packet only used on Unix systems
    fn inject_via_raw_socket(
        &self,
        ip_packet: &[u8],
        info: &PacketInfo,
        interface_ip: &Ipv4Addr,
    ) -> Result<(), Box<dyn std::error::Error>> {
        println!("  🐧 [Linux] Injecting packet via raw socket");

        // Check if we have enough privileges for raw socket operations (Linux only)
        #[cfg(unix)]
        {
            if unsafe { libc::geteuid() } != 0 {
                return Err("Raw socket injection requires root privileges".into());
            }

            // Create raw IP socket
            let sockfd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_RAW, libc::IPPROTO_TCP) };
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
                unsafe {
                    libc::close(sockfd);
                }
                return Err(format!("Failed to set IP_HDRINCL option (errno: {})", errno).into());
            }

            // Create destination sockaddr_in structure
            let mut dest_addr: libc::sockaddr_in = unsafe { std::mem::zeroed() };
            dest_addr.sin_family = libc::AF_INET as libc::sa_family_t;
            dest_addr.sin_port = 0; // Not used for raw sockets
            dest_addr.sin_addr.s_addr = u32::from(info.dst_ip).to_be();

            // Recompute the TCP checksum.
            let tcp_checksum = compute_tcp_checksum(
                &ip_packet,
                ip_packet.len() as u16,
                interface_ip,
                &info.dst_ip,
            )?;

            // Copy the ip_packet into a new array
            let mut ip_packet_copy = ip_packet.to_vec();

            // Replace the src ip in the IP header with our interface.
            ip_packet_copy[12..16].copy_from_slice(&interface_ip.octets());

            ip_packet_copy[36] = (tcp_checksum >> 8) as u8;
            ip_packet_copy[37] = (tcp_checksum & 0xFF) as u8;

            // Send the packet
            let bytes_sent = unsafe {
                libc::sendto(
                    sockfd,
                    ip_packet_copy.as_ptr() as *const libc::c_void,
                    ip_packet_copy.len(),
                    0,
                    &dest_addr as *const _ as *const libc::sockaddr,
                    std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t,
                )
            };

            // Close socket
            unsafe {
                libc::close(sockfd);
            }

            if bytes_sent < 0 {
                let errno = unsafe { *libc::__errno_location() };
                return Err(
                    format!("Failed to send packet via raw socket (errno: {})", errno).into(),
                );
            }

            if bytes_sent as usize != ip_packet_copy.len() {
                return Err(format!(
                    "Partial packet send: {} of {} bytes sent",
                    bytes_sent,
                    ip_packet_copy.len()
                )
                .into());
            }

            println!("  ✅ Raw packet injected: {} bytes sent", bytes_sent);
        }

        println!(
            "     Route: {} -> {} ({})",
            info.src_ip, info.dst_ip, info.protocol_name
        );

        Ok(())
    }

    /// Create a UDP proxy socket bound to the client IP
    fn create_udp_proxy(
        &self,
        packet_info: &PacketInfo,
        dest_addr: SocketAddr,
        tunnel_addr: SocketAddr,
        payload: &[u8],
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Create UDP socket
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.connect(dest_addr)?;

        // Send the payload
        let bytes_sent = socket.send(payload)?;
        println!("✅ UDP packet sent: {} bytes to {}", bytes_sent, dest_addr);

        // TODO: Store socket for receiving responses and implement timeout cleanup
        Ok(())
    }
}

/// Information parsed from an IP packet header
#[derive(Debug)]
struct PacketInfo {
    src_ip: Ipv4Addr,
    dst_ip: Ipv4Addr,
    src_port: u16,
    protocol: u8,
    protocol_name: &'static str,
    packet_size: usize,
}

fn compute_tcp_checksum(
    ip_packet: &[u8],
    ip_packet_len: u16,
    src_ip: &Ipv4Addr,
    dst_ip: &Ipv4Addr,
) -> Result<u16, Box<dyn std::error::Error>> {
    let mut sum: u32 = 0;
    let protocol: u32 = 6;
    let src_ip_bytes = src_ip.octets();
    let dst_ip_bytes = dst_ip.octets();
    sum += ((src_ip_bytes[0] as u32) << 8) + ((src_ip_bytes[1] as u32) << 0);
    sum += ((src_ip_bytes[2] as u32) << 8) + ((src_ip_bytes[3] as u32) << 0);
    sum += ((dst_ip_bytes[0] as u32) << 8) + ((dst_ip_bytes[1] as u32) << 0);
    sum += ((dst_ip_bytes[2] as u32) << 8) + ((dst_ip_bytes[3] as u32) << 0);
    sum += protocol;

    if ip_packet_len < 0x14 {
        return Err("Invalid TCP packet length".into());
    }
    let tcp_packet = &ip_packet[0x14..ip_packet_len as usize];

    sum += tcp_packet.len() as u32;

    // Sum all octet pairs as u16, except from the checksum field.
    for i in 0..tcp_packet.len() / 2 {
        if i == 8 {
            // Skip the checksum field
            continue;
        }

        let mut word = ((tcp_packet[i * 2] as u32) << 8);
        if i * 2 + 1 < tcp_packet.len() {
            word += (tcp_packet[i * 2 + 1] as u32);
        }

        sum += word;
    }

    // Fold 32-bit sum to 16 bits
    while sum >> 16 != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }

    Ok((!sum as u16).into())
}
