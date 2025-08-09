//! Client-side return traffic handler
//!
//! Receives encrypted return traffic from server and injects it back into the network

use crate::forwarding::PacketForwarder;
use std::net::UdpSocket;
use std::sync::Arc;
use std::thread;
use tvpn_common::crypto::TvpnCrypto;

pub struct ReturnTrafficHandler {
    socket: UdpSocket,
    crypto: Arc<TvpnCrypto>,
    forwarder: PacketForwarder,
}

impl ReturnTrafficHandler {
    pub fn new(
        listen_port: u16,
        crypto: Arc<TvpnCrypto>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let bind_addr = format!("127.0.0.1:{}", listen_port);
        let socket = UdpSocket::bind(&bind_addr)?;

        let forwarder = PacketForwarder::new()?;

        println!(
            "🔄 Return traffic handler listening on {}",
            socket.local_addr()?
        );

        Ok(ReturnTrafficHandler {
            socket,
            crypto,
            forwarder,
        })
    }

    /// Start listening for return traffic from the server
    pub fn start_listening(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut buffer = [0u8; 2048];
        let mut packet_count = 0;

        println!("🔄 Waiting for return traffic from VPN server...");

        loop {
            match self.socket.recv_from(&mut buffer) {
                Ok((bytes_received, sender)) => {
                    packet_count += 1;
                    println!(
                        "🔙 Return packet #{} from {}: {} bytes",
                        packet_count, sender, bytes_received
                    );

                    // Decrypt the return packet
                    match self
                        .crypto
                        .decrypt_tunneled_packet(&buffer[..bytes_received])
                    {
                        Ok(ip_packet) => {
                            println!("  ✅ Return packet decrypted: {} bytes", ip_packet.len());

                            // Parse IPv4 header for routing info
                            if ip_packet.len() >= 20 {
                                let src_ip = format!(
                                    "{}.{}.{}.{}",
                                    ip_packet[12], ip_packet[13], ip_packet[14], ip_packet[15]
                                );
                                let dst_ip = format!(
                                    "{}.{}.{}.{}",
                                    ip_packet[16], ip_packet[17], ip_packet[18], ip_packet[19]
                                );
                                let protocol = match ip_packet[9] {
                                    1 => "ICMP",
                                    6 => "TCP",
                                    17 => "UDP",
                                    _ => "Other",
                                };

                                println!(
                                    "  🌐 Return route: {} -> {} ({})",
                                    src_ip, dst_ip, protocol
                                );

                                // Inject the packet back into the local network stack
                                match self.forwarder.forward_packet(&ip_packet) {
                                    Ok(()) => {
                                        println!("  🎉 Return packet injected successfully!");
                                    }
                                    Err(e) => {
                                        println!("  ❌ Return packet injection failed: {}", e);
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            println!("  ❌ Return packet decryption failed: {}", e);
                        }
                    }

                    println!();
                }
                Err(e) => {
                    println!("❌ Error receiving return packet: {}", e);
                    break;
                }
            }
        }

        Ok(())
    }

    /// Start the return traffic handler in a background thread
    pub fn start_background(
        self,
    ) -> thread::JoinHandle<Result<(), Box<dyn std::error::Error + Send + Sync>>> {
        thread::spawn(move || {
            self.start_listening()
                .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> {
                    format!("Return traffic handler error: {}", e).into()
                })
        })
    }
}
