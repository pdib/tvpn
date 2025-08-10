//! TVPN Client - Windows packet capture and tunneling
//!
//! This will capture packets and send them through encrypted UDP tunnel

use pcap::Capture;
use std::sync::Arc;
use tvpn_common::crypto::TvpnCrypto;
use tvpn_common::tvpn_version_banner;
use windivert::prelude::WinDivertFlags;
use windivert::WinDivert;

use crate::interface::get_device_ip4_address;

mod forwarding;
mod interface;
mod packet;
mod return_handler;
mod tunnel;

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

        // Start return traffic handler in background
        let return_crypto = Arc::clone(&crypto);
        let return_handler = return_handler::ReturnTrafficHandler::new(8081, return_crypto)?;
        let _return_thread = return_handler.start_background();
        println!("✓ Return traffic handler started on port 8081");

        // Initialize UDP tunnel to VPN server
        let tunnel = tunnel::UdpTunnel::new(server_addr)?;
        println!("✓ UDP tunnel ready");

        let intercept_packets = true;

        if intercept_packets {
            println!("\nStarting packet interception...");
            let filter = format!("outbound && !loopback && (ip && ip.DstAddr == 8.8.8.8)");
            let priority: i16 = 0;
            let flags = WinDivertFlags::new();

            match WinDivert::network(filter, priority, flags) {
                Ok(wdv) => {
                    const PACKET_MAX_SIZE: usize = 65535;
                    let mut buffer = [0u8; PACKET_MAX_SIZE];
                    loop {
                        match wdv.recv(Some(&mut buffer)) {
                            Ok(packet) => {
                                println!("🤌 Intercepted {} bytes", packet.data.len());
                                // Reinject it as-is
                                match wdv.send(&packet) {
                                    Ok(_) => {
                                        println!("✓ Re-injected packet");
                                    }
                                    Err(e) => {
                                        eprintln!("✗ Failed to reinject packet: {}", e);
                                    }
                                }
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
        } else {
            println!("\nStarting packet capture...");

            // Apply BPF filter for outbound IPv4 traffic only
            let filter = format!(
                "src host {} and ip and not (dst net 192.168.1.0/24) and (dst host 8.8.8.8)",
                local_ip4_address
            );

            // Open the device for capture with BPF filter
            let mut cap = Capture::from_device(target_device.clone())?
                .promisc(true) // Promiscuous mode (capture all packets)
                .snaplen(1500) // Capture full packets (up to 1500 bytes)
                .timeout(1000) // 1 second timeout
                .open()?;

            cap.filter(&filter, true)?;

            println!("✓ Capture session opened successfully!");
            println!("✓ BPF filter applied: {}", filter);

            // Start capturing packets
            let mut packet_count = 0;
            loop {
                match cap.next_packet() {
                    Ok(packet) => {
                        packet_count += 1;

                        // Basic packet info
                        println!("Packet #{}: {} bytes", packet_count, packet.data.len());

                        // Show first few bytes in hex for debugging
                        let preview_len = std::cmp::min(20, packet.data.len());
                        let hex_preview: String = packet.data[..preview_len]
                            .iter()
                            .map(|b| format!("{:02x}", b))
                            .collect::<Vec<_>>()
                            .join(" ");
                        println!("  Data preview: {}", hex_preview);

                        // Basic Ethernet frame parsing (just to see if it works)
                        if packet.data.len() >= 14 {
                            let dst_mac = &packet.data[0..6];
                            let src_mac = &packet.data[6..12];
                            let ethertype = u16::from_be_bytes([packet.data[12], packet.data[13]]);

                            println!(
                                "  Src MAC: {:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
                                src_mac[0],
                                src_mac[1],
                                src_mac[2],
                                src_mac[3],
                                src_mac[4],
                                src_mac[5]
                            );
                            println!(
                                "  Dst MAC: {:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
                                dst_mac[0],
                                dst_mac[1],
                                dst_mac[2],
                                dst_mac[3],
                                dst_mac[4],
                                dst_mac[5]
                            );
                            println!(
                                "  EtherType: 0x{:04x} ({})",
                                ethertype,
                                match ethertype {
                                    0x0800 => "IPv4",
                                    0x86dd => "IPv6",
                                    0x0806 => "ARP",
                                    _ => "Other",
                                }
                            );

                            // BPF already filtered for outbound IPv4, so parse directly
                            if let Some(ip_header) = packet::Ipv4Header::parse(&packet.data[14..]) {
                                // Extract the raw IP packet (this is what we'll tunnel!)
                                let ip_packet = &packet.data[14..];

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
                                        let enc_preview_len =
                                            std::cmp::min(16, encrypted_data.len());
                                        let enc_hex: String = encrypted_data[..enc_preview_len]
                                            .iter()
                                            .map(|b| format!("{:02x}", b))
                                            .collect::<Vec<_>>()
                                            .join(" ");
                                        println!("     Encrypted data: {}", enc_hex);

                                        // SEND TO VPN SERVER via UDP tunnel!
                                        match tunnel.send_packet(&nonce, &encrypted_data) {
                                            Ok(()) => {
                                                println!(
                                                    "  🌐 Packet sent to VPN server successfully!"
                                                );
                                            }
                                            Err(e) => {
                                                println!(
                                                    "  ❌ Failed to send to VPN server: {}",
                                                    e
                                                );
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
                        println!();
                    }
                    Err(e) => {
                        // Timeout is normal, just continue
                        if e.to_string().contains("timeout") {
                            continue;
                        }
                        println!("Error capturing packet: {}", e);
                        break;
                    }
                }
            }
        }

        println!("\n🎉 Packet capture test completed successfully!");
    }

    Ok(())
}
