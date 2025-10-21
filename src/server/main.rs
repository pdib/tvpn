//! TVPN Server - Receives and decrypts tunneled packets
//!
//! Receives encrypted packets from client and decrypts them

use std::net::{Ipv4Addr, UdpSocket};
use std::net::{SocketAddr, TcpStream};
use std::process::Command;
use std::sync::Arc;
use std::thread;
use tvpn_common::crypto::TvpnCrypto;
use tvpn_common::tvpn_version_banner;

mod capture;
mod forwarding;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Lightweight CLI: support --version
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--version") {
        println!("{}", tvpn_version_banner!());
        return Ok(());
    }

    println!("TVPN Server - Bidirectional Packet Forwarding");
    println!("{}", tvpn_version_banner!());
    println!("==============================================");

    // Get port from environment variable or use default
    let port = std::env::var("TVPN_PORT").unwrap_or_else(|_| "8080".to_string());
    let bind_addr = format!("0.0.0.0:{}", port); // Bind to all interfaces for remote access

    // Initialize encryption/decryption with same PSK as client
    let crypto = Arc::new(TvpnCrypto::new("test-shared-secret-key-2024"));
    println!("✓ Encryption/Decryption initialized with harcoded PSK");

    // Get the IP of the interface we'll use for forwarding.
    let interface_ip_str = std::env::var("TVPN_INTERFACE_IP").unwrap_or_else(|_| {
        // Try to get the default interface IP automatically using Linux commands
        match get_default_interface_ip() {
            Ok(ip) => ip,
            Err(_) => "127.0.0.1".to_string(), // Fallback to localhost
        }
    });

    println!("✓ Using interface IP: {}", interface_ip_str);
    let interface_ip: Ipv4Addr = interface_ip_str.parse().unwrap();

    // Initialize packet forwarder for outbound traffic
    let forwarder = forwarding::PacketForwarder::new()?;

    // Initialize return traffic capture with shared client routes
    let mut return_capture = capture::ReturnTrafficCapture::new(forwarder.get_client_routes())?;
    return_capture.start_capture()?;

    // Bind to the specified address
    let socket = UdpSocket::bind(&bind_addr)?;
    println!("✓ Server listening on {}", socket.local_addr()?);
    println!("✓ Waiting for encrypted packets from TVPN clients...\n");

    // Clone socket for return traffic thread
    let return_socket = socket.try_clone()?;
    let return_crypto = Arc::clone(&crypto);

    // Start return traffic capture in background thread
    thread::spawn(move || {
        if let Err(e) = handle_return_traffic(return_capture, return_socket, return_crypto) {
            println!("❌ Return traffic handler error: {}", e);
        }
    });

    let mut packet_count = 0;
    let mut buffer = [0u8; 2048]; // Max UDP payload

    loop {
        // Receive packet from client
        match socket.recv_from(&mut buffer) {
            Ok((bytes_received, sender)) => {
                packet_count += 1;

                println!(
                    "📦 Packet #{} from {}: {} bytes",
                    packet_count, sender, bytes_received
                );

                // DECRYPT THE TUNNELED PACKET!
                match crypto.decrypt_tunneled_packet(&buffer[..bytes_received]) {
                    Ok(ip_packet) => {
                        println!("  ✅ Decryption successful!");
                        println!("  📄 Original IP packet: {} bytes", ip_packet.len());

                        // Show decrypted IP packet in hex
                        let ip_preview_len = std::cmp::min(120, ip_packet.len());
                        let ip_hex: String = ip_packet[..ip_preview_len]
                            .iter()
                            .map(|b| format!("{:02x}", b))
                            .collect::<Vec<_>>()
                            .join(" ");
                        println!("  📄 IP packet: {}", ip_hex);

                        // Parse IPv4 header to show routing info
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
                                "  🌐 Outbound route: {} -> {} ({})",
                                src_ip, dst_ip, protocol
                            );

                            // Register client for return traffic (use source IP as client identifier)
                            //
                            // Key insight: We register the mapping client_real_ip → client_tunnel_address
                            //
                            // Example: Client 192.168.1.100:12345 sends packet with source IP 192.168.1.100
                            // We register: 192.168.1.100 → 192.168.1.100:12345
                            //
                            // Later when return traffic arrives (e.g., 8.8.8.8 → 192.168.1.100),
                            // we look up 192.168.1.100 in the table and route it back to 192.168.1.100:12345
                            //
                            // The sender variable contains the client's UDP tunnel address
                            // The src_ip variable contains the client's real IP from the packet header
                            if let Ok(client_ip) = src_ip.parse::<Ipv4Addr>() {
                                forwarder.register_client(client_ip, sender);
                                println!(
                                    "  📝 Client registered for return traffic: {} → {}",
                                    client_ip, sender
                                );
                            }

                            // FORWARD THE PACKET TO ITS DESTINATION!
                            match forwarder.forward_packet(&ip_packet, sender, &interface_ip) {
                                Ok(()) => {
                                    println!("  🎉 Outbound packet forwarded successfully!");
                                }
                                Err(e) => {
                                    println!("  ❌ Outbound forwarding failed: {}", e);
                                }
                            }
                        }
                    }
                    Err(e) => {
                        println!("  ❌ Decryption failed: {}", e);

                        // Show packet format for debugging
                        if bytes_received >= 12 {
                            let nonce = &buffer[..12];
                            let encrypted_data = &buffer[12..bytes_received];

                            let nonce_hex: String = nonce
                                .iter()
                                .map(|b| format!("{:02x}", b))
                                .collect::<Vec<_>>()
                                .join(" ");
                            println!("  🔑 Nonce: {}", nonce_hex);

                            let preview_len = std::cmp::min(16, encrypted_data.len());
                            let encrypted_hex: String = encrypted_data[..preview_len]
                                .iter()
                                .map(|b| format!("{:02x}", b))
                                .collect::<Vec<_>>()
                                .join(" ");
                            println!("  🔒 Encrypted: {}", encrypted_hex);
                        }
                    }
                }

                println!();
            }
            Err(e) => {
                println!("❌ Error receiving packet: {}", e);
                break;
            }
        }
    }

    Ok(())
}

/// Handle return traffic capture and forwarding back to clients
fn handle_return_traffic(
    mut capture: capture::ReturnTrafficCapture,
    socket: UdpSocket,
    crypto: Arc<TvpnCrypto>,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("🔄 Return traffic handler started");

    capture.process_return_traffic(|ip_packet, client_addr| {
        // Encrypt the return packet
        match crypto.encrypt_to_tunnel_packet(ip_packet) {
            Ok(encrypted_packet) => {
                // Send encrypted return packet back to client
                match socket.send_to(&encrypted_packet, client_addr) {
                    Ok(bytes_sent) => {
                        println!(
                            "🔙 Return packet sent to {}: {} bytes",
                            client_addr, bytes_sent
                        );
                    }
                    Err(e) => {
                        println!("❌ Failed to send return packet: {}", e);
                    }
                }
            }
            Err(e) => {
                println!("❌ Failed to encrypt return packet: {}", e);
            }
        }
        Ok(())
    })?;

    Ok(())
}

/// Get the IP address of the default network interface using Linux commands
fn get_default_interface_ip() -> Result<String, Box<dyn std::error::Error>> {
    // Get default route interface
    let output = Command::new("ip")
        .args(&["route", "show", "default"])
        .output()?;

    let route_output = String::from_utf8(output.stdout)?;

    // Parse interface name from "default via ... dev <interface> ..."
    let interface = route_output
        .split_whitespace()
        .skip_while(|&word| word != "dev")
        .nth(1)
        .ok_or("Could not find default interface")?;

    // Get IP address of the interface
    let output = Command::new("ip")
        .args(&["addr", "show", interface])
        .output()?;

    let addr_output = String::from_utf8(output.stdout)?;

    // Parse IP from "inet <ip>/prefix ..."
    for line in addr_output.lines() {
        if let Some(inet_pos) = line.find("inet ") {
            let ip_part = &line[inet_pos + 5..];
            if let Some(slash_pos) = ip_part.find('/') {
                return Ok(ip_part[..slash_pos].trim().to_string());
            }
        }
    }

    Err("Could not parse interface IP".into())
}
