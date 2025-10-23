//! Client-side packet forwarding/injection
//!
//! Injects return traffic packets back into the local network stack

use std::sync::Arc;

use windivert::{layer::NetworkLayer, WinDivert};

pub struct PacketForwarder;

impl PacketForwarder {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        println!("✅ Packet injection enabled (WinDivert)");
        Ok(PacketForwarder)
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
        self.inject_packet(ip_packet, &info, wdv)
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
