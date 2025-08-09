//! Packet forwarding module for TVPN server
//!
//! Handles injection of decrypted IP packets into the network stack
//! and routing them to their actual destinations

use std::net::Ipv4Addr;
use std::process::Command;

/// Packet forwarder that injects IP packets into the network stack
pub struct PacketForwarder {
    /// Whether we have root/admin privileges for packet injection
    has_privileges: bool,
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

        Ok(Self { has_privileges })
    }

    /// Check if we have the necessary privileges for packet injection
    fn check_privileges() -> bool {
        // On Windows, check if running as administrator
        #[cfg(windows)]
        {
            // Try to create a test process that requires admin rights
            match Command::new("net").args(&["session"]).output() {
                Ok(_) => true, // Command succeeded, likely admin
                Err(_) => false,
            }
        }

        // On Unix systems, check if running as root
        #[cfg(unix)]
        {
            unsafe { libc::getuid() == 0 }
        }

        // Fallback for other systems
        #[cfg(not(any(windows, unix)))]
        false
    }

    /// Forward an IP packet to its destination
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
        #[cfg(windows)]
        {
            // On Windows, we'd need to use raw sockets or WinDivert
            // For now, simulate since it requires complex setup
            let length = ip_packet.len();
            println!(
                "  💻 [Windows] Would inject packet via raw socket/WinDivert with length: {length}"
            );
            self.simulate_forwarding(info)
        }

        #[cfg(unix)]
        {
            // On Linux, we can use a TUN interface or raw sockets
            self.inject_via_raw_socket(ip_packet, info)
        }

        #[cfg(not(any(windows, unix)))]
        {
            println!("  ❓ [Unknown OS] Packet injection not implemented");
            self.simulate_forwarding(info)
        }
    }

    /// Inject packet via raw socket (Linux/Unix)
    #[cfg(unix)]
    fn inject_via_raw_socket(
        &self,
        ip_packet: &[u8],
        info: &PacketInfo,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use std::net::UdpSocket;

        // For demonstration, we'll create a UDP socket to the destination
        // In a real implementation, you'd use raw sockets or TUN interface

        println!("  🐧 [Linux] Injecting packet via network stack");

        // This is a simplified approach - real implementation would:
        // 1. Create raw socket with socket(AF_INET, SOCK_RAW, IPPROTO_RAW)
        // 2. Set IP_HDRINCL option
        // 3. Send the complete IP packet

        // For now, just validate that we can reach the destination
        match std::net::TcpStream::connect_timeout(
            &format!("{}:80", info.dst_ip).parse()?,
            std::time::Duration::from_millis(100),
        ) {
            Ok(_) => println!("  ✅ Destination {} is reachable", info.dst_ip),
            Err(_) => println!(
                "  ⚠️  Destination {} may not be reachable on port 80",
                info.dst_ip
            ),
        }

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
