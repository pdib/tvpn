//! TVPN Client - Windows packet capture and tunneling
//!
//! This will capture packets and send them through encrypted UDP tunnel

use windivert::layer::NetworkLayer;
use std::sync::Arc;
use tvpn_common::crypto::TvpnCrypto;
use tvpn_common::tvpn_version_banner;
use windivert::prelude::WinDivertFlags;
use windivert::WinDivert;

use crate::interface::get_device_ip4_address;

mod forwarding;
mod interface;
mod packet;
mod tunnel;

/// Check if running with administrative privileges on Windows
fn is_elevated() -> bool {
    // Try to create a WinDivert handle - this requires admin privileges
    use windivert::prelude::*;
    
    match WinDivert::network("false", 0, WinDivertFlags::new()) {
        Ok(_) => true,
        Err(_) => false,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!("TVPN Client - Packet Capture");

    // Check for command line arguments
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 && args[1] == "--version" {
        println!("{}", tvpn_version_banner!());
        return Ok(());
    }

    if args.len() > 1 && args[1] == "--list-interfaces" {
        // Show interface discovery functionality
        interface::list_interfaces()?;
        return Ok(());
    }

    println!("TVPN Client - Packet Capture");
    println!("{}", tvpn_version_banner!());
    println!("=============================");

    // Check for administrative privileges (required for WinDivert)
    if !is_elevated() {
        eprintln!("\n❌ ERROR: Administrative privileges required!");
        eprintln!("Please run this program as Administrator.");
        eprintln!("Right-click the executable and select 'Run as administrator'\n");
        return Err("Administrative privileges required".into());
    }
    println!("✅ Running with administrative privileges");

    // Get server address from command line or use default
    let server_addr = if args.len() > 1 && args[1].starts_with("--server=") {
        args[1].strip_prefix("--server=").unwrap()
    } else {
        "127.0.0.1:8080" // Default local server for testing
    };

    println!("VPN Server: {}", server_addr);
    println!("Tip: Use --list-interfaces to see all available interfaces");
    println!("Tip: Use --server=IP:PORT to specify VPN server\n");

    // Hardcoded interface for now - our main ethernet adapter
    let target_interface = r"\Device\NPF_{B9E2D480-FA73-498F-BB60-11E53A39A0E6}";

    println!("Target interface: {}", target_interface);
    println!("Looking for the interface...\n");

    // Find our target interface using the interface module
    let target_device = interface::find_interface_by_name(target_interface)?;

    println!("✓ Found target interface:");
    println!(
        "  Description: {}",
        target_device
            .desc
            .as_ref()
            .unwrap_or(&"Unknown".to_string())
    );
    if let Some(local_ip4_address) = get_device_ip4_address(&target_device) {
        println!("  IPv4 Address: {}", local_ip4_address);

        // Initialize encryption with a test PSK
        let crypto = Arc::new(TvpnCrypto::new("test-shared-secret-key-2024"));
        println!("✓ Encryption initialized with test PSK");

        // Initialize UDP tunnel to VPN server
        let tunnel = tunnel::UdpTunnel::new(server_addr)?;
        println!("✓ UDP tunnel ready");

        // Start capturing packets
        let mut packet_count = 0;

        println!("\nStarting packet interception...");
        let filter = format!("outbound && !loopback && (ip && (ip.DstAddr == 8.8.8.8 || ip.DstAddr == 34.117.59.81))");
        let priority: i16 = 0;
        let flags = WinDivertFlags::new();

        match WinDivert::network(filter, priority, flags) {
            Ok(wdv) => {
                const PACKET_MAX_SIZE: usize = 65535;
                let mut buffer = [0u8; PACKET_MAX_SIZE];
                // Start return traffic handler in background using the same tunnel socket
                let _wdv = Arc::new(wdv);
                let return_wdv = Arc::clone(&_wdv);
                let return_crypto = Arc::clone(&crypto);
                let return_tunnel = tunnel.try_clone()?;
                let _return_thread = std::thread::spawn(move || {
                    if let Err(e) = handle_return_traffic(return_tunnel, return_crypto, return_wdv) {
                        eprintln!("❌ Return traffic handler error: {}", e);
                    }
                });
                println!("✓ Return traffic handler started");

                loop {
                    match _wdv.recv(Some(&mut buffer)) {
                        Ok(packet) => {
                            packet_count += 1;
                            // WinDivert captures the packet without its Ethernet header
                            let packet_data = &packet.data;
                            println!("Packet #{}: {} bytes", packet_count, packet_data.len());

                            // Encrypt and send packet to vpn
                            encrypt_and_send_packet(&crypto, &tunnel, packet_data);
                        }
                        Err(e) => {
                            eprintln!("✗ Failed to receive packet: {}", e);
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("✗ Failed to open WinDivert network handle: {}", e);
            }
        }
    }

    Ok(())
}

/// Handle return traffic from VPN server
fn handle_return_traffic(
    tunnel: tunnel::UdpTunnel,
    crypto: Arc<TvpnCrypto>,
    wdv: Arc<WinDivert<NetworkLayer>>
) -> Result<(), Box<dyn std::error::Error>> {
    println!("🔄 Return traffic handler started - listening for encrypted packets from server");

    let forwarder = forwarding::PacketForwarder::new()?;
    let mut packet_count = 0;

    loop {
        match tunnel.receive_packet() {
            Ok(encrypted_packet) => {
                packet_count += 1;
                println!(
                    "🔙 Return packet #{}: {} bytes",
                    packet_count,
                    encrypted_packet.len()
                );

                // Decrypt the return packet
                match crypto.decrypt_tunneled_packet(&encrypted_packet) {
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

                            println!("  🌐 Return route: {} -> {} ({})", src_ip, dst_ip, protocol);

                            // Inject the packet back into the local network stack
                            match forwarder.forward_packet(&ip_packet, &wdv) {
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
                // Check if it's a timeout (normal) or a real error
                if e.to_string().contains("timed out") || e.to_string().contains("os error 10060") {
                    // Timeout is normal when no return traffic
                    continue;
                }
                eprintln!("❌ Error receiving return packet: {}", e);
                break;
            }
        }
    }

    Ok(())
}

fn encrypt_and_send_packet(
    crypto: &Arc<TvpnCrypto>,
    tunnel: &tunnel::UdpTunnel,
    packet_data: &[u8],
) {
    // BPF already filtered for outbound IPv4, so parse directly
    if let Some(ip_header) = packet::Ipv4Header::parse(&packet_data) {
        // Extract the raw IP packet (this is what we'll tunnel!)
        let ip_packet = packet_data;

        println!(
            "  🚀 TUNNEL THIS: {} -> {} ({})",
            ip_header.src_ip_string(),
            ip_header.dst_ip_string(),
            ip_header.protocol_name()
        );
        println!(
            "  📦 IP packet: {} bytes (ready for encryption)",
            ip_packet.len()
        );

        // Show first few bytes of the IP packet
        let ip_preview_len = std::cmp::min(16, ip_packet.len());
        let ip_hex: String = ip_packet[..ip_preview_len]
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<Vec<_>>()
            .join(" ");
        println!("  🔒 IP data: {}", ip_hex);

        // ENCRYPT THE PACKET!
        match crypto.encrypt_packet(ip_packet) {
            Ok((nonce, encrypted_data)) => {
                println!("  ✅ Encrypted successfully!");
                println!("     Nonce: {} bytes", nonce.len());
                println!(
                    "     Encrypted: {} bytes (includes auth tag)",
                    encrypted_data.len()
                );

                // Show encrypted data preview
                let enc_preview_len = std::cmp::min(16, encrypted_data.len());
                let enc_hex: String = encrypted_data[..enc_preview_len]
                    .iter()
                    .map(|b| format!("{:02x}", b))
                    .collect::<Vec<_>>()
                    .join(" ");
                println!("     Encrypted data: {}", enc_hex);

                // SEND TO VPN SERVER via UDP tunnel!
                match tunnel.send_packet(&nonce, &encrypted_data) {
                    Ok(()) => {
                        println!("  🌐 Packet sent to VPN server successfully!");
                    }
                    Err(e) => {
                        println!("  ❌ Failed to send to VPN server: {}", e);
                    }
                }

                // Test decryption to verify it works (for debugging)
                match crypto.decrypt_packet(&nonce, &encrypted_data) {
                    Ok(decrypted) => {
                        if decrypted == ip_packet {
                            println!("  ✅ Decryption verified - round trip successful!");
                        } else {
                            println!("  ❌ Decryption mismatch!");
                        }
                    }
                    Err(e) => println!("  ❌ Decryption failed: {}", e),
                }
            }
            Err(e) => println!("  ❌ Encryption failed: {}", e),
        }
    }
}
