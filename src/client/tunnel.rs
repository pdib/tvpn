//! UDP tunnel for sending encrypted packets to VPN server
//!
//! Handles the UDP communication layer between client and server

use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

/// UDP tunnel for communicating with VPN server
pub struct UdpTunnel {
    socket: UdpSocket,
    server_addr: SocketAddr,
}

impl UdpTunnel {
    /// Create new UDP tunnel to VPN server
    pub fn new(server_addr: &str) -> Result<Self, Box<dyn std::error::Error>> {
        // Parse server address
        let server_addr: SocketAddr = server_addr
            .parse()
            .map_err(|e| format!("Invalid server address '{}': {}", server_addr, e))?;

        // Bind to any available local port
        let socket = UdpSocket::bind("0.0.0.0:0")
            .map_err(|e| format!("Failed to bind UDP socket: {}", e))?;

        // Set reasonable timeouts
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .map_err(|e| format!("Failed to set read timeout: {}", e))?;
        socket
            .set_write_timeout(Some(Duration::from_secs(5)))
            .map_err(|e| format!("Failed to set write timeout: {}", e))?;

        println!("✓ UDP tunnel created to {}", server_addr);
        println!("  Local port: {}", socket.local_addr()?.port());

        Ok(Self {
            socket,
            server_addr,
        })
    }

    /// Send data packet to VPN server
    ///
    /// Packet format: [12-byte nonce][data with auth tag]
    pub fn send_packet(&self, nonce: &[u8], data: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
        // Create packet: nonce + data
        let mut packet = Vec::with_capacity(nonce.len() + data.len());
        packet.extend_from_slice(nonce);
        packet.extend_from_slice(data);

        // Send to server
        let bytes_sent = self
            .socket
            .send_to(&packet, self.server_addr)
            .map_err(|e| format!("Failed to send packet: {}", e))?;

        if bytes_sent != packet.len() {
            return Err(format!("Partial send: {} of {} bytes", bytes_sent, packet.len()).into());
        }

        println!(
            "  📡 Sent {} bytes to server (nonce: {}, data: {})",
            bytes_sent,
            nonce.len(),
            data.len()
        );

        Ok(())
    }

    /// Receive return traffic from VPN server
    pub fn receive_packet(&self) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut buffer = [0u8; 2048]; // Max UDP payload

        let (bytes_received, sender) = self
            .socket
            .recv_from(&mut buffer)
            .map_err(|e| format!("Failed to receive response: {}", e))?;

        // Verify it's from our server
        if sender != self.server_addr {
            return Err(format!("Received packet from unexpected sender: {}", sender).into());
        }

        println!("  📡 Received {} bytes from server", bytes_received);
        Ok(buffer[..bytes_received].to_vec())
    }
    
    /// Clone the socket for use in another thread
    pub fn try_clone(&self) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            socket: self.socket.try_clone()?,
            server_addr: self.server_addr,
        })
    }

    /// Get local address info
    #[allow(dead_code)]
    pub fn local_addr(&self) -> Result<SocketAddr, std::io::Error> {
        self.socket.local_addr()
    }

    /// Get server address
    #[allow(dead_code)]
    pub fn server_addr(&self) -> SocketAddr {
        self.server_addr
    }
}
