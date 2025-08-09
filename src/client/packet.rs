//! Packet parsing utilities
//!
//! Basic IPv4 header parsing for captured network packets

/// IPv4 header information extracted from a packet
#[derive(Debug)]
#[allow(dead_code)]
pub struct Ipv4Header {
    pub version: u8,
    pub header_length: u8, // In 4-byte words
    pub total_length: u16, // Total packet size in bytes
    pub protocol: u8,      // TCP=6, UDP=17, ICMP=1
    pub src_ip: [u8; 4],
    pub dst_ip: [u8; 4],
}

impl Ipv4Header {
    /// Parse IPv4 header from packet data (starting at IP header, not Ethernet)
    pub fn parse(data: &[u8]) -> Option<Self> {
        // Need at least 20 bytes for basic IPv4 header
        if data.len() < 20 {
            return None;
        }

        // First byte: Version (4 bits) + Header Length (4 bits)
        let version_ihl = data[0];
        let version = (version_ihl >> 4) & 0x0F;
        let header_length = version_ihl & 0x0F;

        // Only handle IPv4
        if version != 4 {
            return None;
        }

        // Extract fields from fixed positions
        let total_length = u16::from_be_bytes([data[2], data[3]]);
        let protocol = data[9];

        let src_ip = [data[12], data[13], data[14], data[15]];
        let dst_ip = [data[16], data[17], data[18], data[19]];

        Some(Ipv4Header {
            version,
            header_length,
            total_length,
            protocol,
            src_ip,
            dst_ip,
        })
    }

    /// Format IP address as string
    pub fn src_ip_string(&self) -> String {
        format!(
            "{}.{}.{}.{}",
            self.src_ip[0], self.src_ip[1], self.src_ip[2], self.src_ip[3]
        )
    }

    pub fn dst_ip_string(&self) -> String {
        format!(
            "{}.{}.{}.{}",
            self.dst_ip[0], self.dst_ip[1], self.dst_ip[2], self.dst_ip[3]
        )
    }

    /// Get protocol name
    pub fn protocol_name(&self) -> &'static str {
        match self.protocol {
            1 => "ICMP",
            6 => "TCP",
            17 => "UDP",
            _ => "Other",
        }
    }
}
