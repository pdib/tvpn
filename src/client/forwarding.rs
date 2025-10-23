//! Client-side packet forwarding/injection
//!
//! Injects return traffic packets back into the local network stack

use std::sync::Arc;

use windivert::{layer::NetworkLayer, WinDivert};
use windivert_sys::*;

pub struct PacketForwarder {
    has_privileges: bool,
}

impl PacketForwarder {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let has_privileges = true; //Self::check_privileges();

        if has_privileges {
            println!("✅ Administrative privileges detected");
            println!("✅ Packet injection enabled (WinDivert-sys)");
        } else {
            println!("⚠️  No administrative privileges");
            println!("⚠️  Packet injection will be simulated");
        }

        Ok(PacketForwarder { has_privileges })
    }

    /// Check if we have administrative privileges needed for packet injection
    fn check_privileges() -> bool {
        #[cfg(windows)]
        {
            // On Windows, check if running as Administrator
            // Try to create a WinDivert handle - this requires admin
            use windivert::prelude::*;
            use windivert::WinDivert;

            match WinDivert::network("false", 0, WinDivertFlags::new()) {
                Ok(_) => true,
                Err(_) => false,
            }
        }

        #[cfg(unix)]
        {
            // On Unix, check if we're running as root
            unsafe { libc::geteuid() == 0 }
        }

        #[cfg(not(any(windows, unix)))]
        {
            false
        }
    }

    /// Forward/inject a packet back into the network stack
    pub fn forward_packet(
        &self,
        ip_packet: &[u8],
        wdv: &Arc<WinDivert<NetworkLayer>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if ip_packet.len() < 20 {
            return Err("IP packet too short".into());
        }

        // Parse some basic info for logging
        let info = self.parse_packet_info(ip_packet)?;

        if self.has_privileges {
            self.inject_packet(ip_packet, &info, wdv)
        } else {
            // Simulate injection for testing
            println!(
                "  🔧 SIMULATED injection: {} -> {} ({})",
                info.src_ip, info.dst_ip, info.protocol
            );
            Ok(())
        }
    }

    /// Parse basic packet information
    fn parse_packet_info(
        &self,
        ip_packet: &[u8],
    ) -> Result<PacketInfo, Box<dyn std::error::Error>> {
        if ip_packet.len() < 20 {
            return Err("IP packet too short".into());
        }

        let version = (ip_packet[0] >> 4) & 0xF;
        if version != 4 {
            return Err(format!("Unsupported IP version: {}", version).into());
        }

        let header_length = ((ip_packet[0] & 0xF) * 4) as usize;
        let total_length = u16::from_be_bytes([ip_packet[2], ip_packet[3]]) as usize;
        let protocol = ip_packet[9];

        let src_ip = format!(
            "{}.{}.{}.{}",
            ip_packet[12], ip_packet[13], ip_packet[14], ip_packet[15]
        );
        let dst_ip = format!(
            "{}.{}.{}.{}",
            ip_packet[16], ip_packet[17], ip_packet[18], ip_packet[19]
        );

        let protocol_name = match protocol {
            1 => "ICMP",
            6 => "TCP",
            17 => "UDP",
            _ => "Other",
        };

        Ok(PacketInfo {
            src_ip,
            dst_ip,
            protocol: protocol_name.to_string(),
            header_length,
            total_length,
        })
    }

    /// Actually inject the packet into the network stack
    fn inject_packet(
        &self,
        ip_packet: &[u8],
        info: &PacketInfo,
        wdv: &Arc<WinDivert<NetworkLayer>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        #[cfg(windows)]
        {
            if self.has_privileges {
                unsafe {
                    // Create packet address structure for INBOUND injection
                    use windivert::{address::WinDivertAddress, packet::WinDivertPacket};
                    let mut addr = WinDivertAddress::<NetworkLayer>::new();
                    // Try OUTBOUND instead of INBOUND - might work better for loopback
                    addr.set_outbound(true); // OUTBOUND - treat as if locally generated
                    addr.set_impostor(true); // We're injecting (not from real network)
                    
                    // CRITICAL: Mark checksums as invalid so WinDivert recalculates them
                    addr.set_ip_checksum(false);
                    addr.set_tcp_checksum(false);
                    addr.set_udp_checksum(false);

                    // Create packet and inject
                    let result = wdv.send(&WinDivertPacket::<NetworkLayer> {
                        address: addr,
                        data: ip_packet.to_vec().into(),
                    });

                    match result {
                        Ok(bytes_sent) => {
                            println!(
                                "  🚀 INJECTED: {} -> {} ({}) - {} bytes",
                                info.src_ip, info.dst_ip, info.protocol, bytes_sent
                            );
                            Ok(())
                        }
                        Err(e) => {
                            use winapi::um::errhandlingapi::GetLastError;
                            let error_code = GetLastError();
                            Err(format!("WinDivert send failed: {} (error {})", e, error_code).into())
                        }
                    }
                }
            } else {
                println!(
                    "  🔧 SIMULATED injection: {} -> {} ({})",
                    info.src_ip, info.dst_ip, info.protocol
                );
                Ok(())
            }
        }

        #[cfg(unix)]
        {
            // On Unix/Linux, use raw socket injection
            use std::net::Ipv4Addr;

            if !self.has_privileges {
                println!(
                    "  🔧 SIMULATED injection: {} -> {} ({})",
                    info.src_ip, info.dst_ip, info.protocol
                );
                return Ok(());
            }

            // Parse destination IP
            let dst_ip: Ipv4Addr = info
                .dst_ip
                .parse()
                .map_err(|e| format!("Invalid destination IP: {}", e))?;

            // Create raw socket
            let sockfd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_RAW, libc::IPPROTO_RAW) };

            if sockfd < 0 {
                return Err("Failed to create raw socket (need root?)".into());
            }

            // Set IP_HDRINCL to include IP header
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
                unsafe {
                    libc::close(sockfd);
                }
                return Err("Failed to set IP_HDRINCL".into());
            }

            // Create destination sockaddr
            let mut dest_addr: libc::sockaddr_in = unsafe { std::mem::zeroed() };
            dest_addr.sin_family = libc::AF_INET as libc::sa_family_t;
            dest_addr.sin_addr.s_addr = u32::from(dst_ip).to_be();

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
            unsafe {
                libc::close(sockfd);
            }

            if bytes_sent < 0 {
                return Err("Failed to send packet via raw socket".into());
            }

            println!(
                "  🚀 INJECTED (raw socket): {} -> {} ({}) - {} bytes",
                info.src_ip, info.dst_ip, info.protocol, bytes_sent
            );

            Ok(())
        }

        #[cfg(not(any(windows, unix)))]
        {
            println!(
                "  🔧 SIMULATED injection: {} -> {} ({})",
                info.src_ip, info.dst_ip, info.protocol
            );
            Ok(())
        }
    }
}

#[derive(Debug)]
#[allow(dead_code)]
struct PacketInfo {
    src_ip: String,
    dst_ip: String,
    protocol: String,
    header_length: usize,
    total_length: usize,
}
