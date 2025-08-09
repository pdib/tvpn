//! Test for bidirectional VPN communication
//!
//! This test simulates the bidirectional flow:
//! 1. Client sends packet to server
//! 2. Server processes and "forwards" packet
//! 3. Server captures "return traffic" and sends back to client
//! 4. Client receives and processes return packet

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tvpn_common::crypto::TvpnCrypto;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 TVPN Bidirectional Communication Test");
    println!("========================================");
    
    // Shared crypto for both client and server
    let crypto = Arc::new(TvpnCrypto::new("test-shared-secret-key-2024"));
    
    // Test IP packet (simulated)
    let test_packet = create_test_ip_packet();
    println!("📦 Test packet created: {} bytes", test_packet.len());
    print_packet_info(&test_packet);
    
    // === CLIENT SIDE: Encrypt and send ===
    println!("\n🔒 CLIENT: Encrypting packet...");
    let encrypted_packet = crypto.encrypt_to_tunnel_packet(&test_packet)?;
    println!("✅ Encrypted: {} bytes (nonce: 12, data+tag: {})", 
        encrypted_packet.len(), encrypted_packet.len() - 12);
    
    // === SERVER SIDE: Receive and decrypt ===
    println!("\n🔓 SERVER: Decrypting received packet...");
    let decrypted_packet = crypto.decrypt_tunneled_packet(&encrypted_packet)?;
    println!("✅ Decrypted: {} bytes", decrypted_packet.len());
    
    // Verify packets match
    if test_packet == decrypted_packet {
        println!("✅ Packets match - encryption/decryption successful!");
    } else {
        println!("❌ Packet mismatch!");
        return Err("Packet verification failed".into());
    }
    
    // === SERVER SIDE: Forward packet (simulated) ===
    println!("\n🌐 SERVER: Forwarding packet to destination...");
    println!("   📍 Destination: {} -> {}", 
        format_ip(&decrypted_packet[12..16]), 
        format_ip(&decrypted_packet[16..20]));
    println!("   ✅ Packet forwarded (simulated)");
    
    // === SIMULATE RETURN TRAFFIC ===
    println!("\n🔙 SIMULATING: Return traffic from destination...");
    let return_packet = create_return_packet(&decrypted_packet);
    println!("📦 Return packet: {} bytes", return_packet.len());
    print_packet_info(&return_packet);
    
    // === SERVER SIDE: Encrypt return traffic ===
    println!("\n🔒 SERVER: Encrypting return packet...");
    let encrypted_return = crypto.encrypt_to_tunnel_packet(&return_packet)?;
    println!("✅ Return packet encrypted: {} bytes", encrypted_return.len());
    
    // === CLIENT SIDE: Decrypt return traffic ===
    println!("\n🔓 CLIENT: Decrypting return packet...");
    let final_return = crypto.decrypt_tunneled_packet(&encrypted_return)?;
    println!("✅ Return packet decrypted: {} bytes", final_return.len());
    
    // Verify return packet
    if return_packet == final_return {
        println!("✅ Return packets match - bidirectional flow successful!");
    } else {
        println!("❌ Return packet mismatch!");
        return Err("Return packet verification failed".into());
    }
    
    println!("\n🎉 BIDIRECTIONAL VPN TEST PASSED!");
    println!("✅ Outbound: Client → Server → Destination");
    println!("✅ Return:   Destination → Server → Client");
    println!("✅ All encryption/decryption operations successful");
    
    Ok(())
}

/// Create a test IPv4 packet (TCP SYN from client to server)
fn create_test_ip_packet() -> Vec<u8> {
    vec![
        // IPv4 header (20 bytes)
        0x45, 0x00, 0x00, 0x28, // Version, IHL, DSCP, ECN, Total Length
        0x12, 0x34, 0x40, 0x00, // Identification, Flags, Fragment Offset
        0x40, 0x06, 0x00, 0x00, // TTL, Protocol (TCP), Header Checksum
        192, 168, 1, 100,       // Source IP: 192.168.1.100
        8, 8, 8, 8,             // Destination IP: 8.8.8.8
        
        // TCP header (20 bytes) 
        0x04, 0x00, 0x00, 0x50, // Source Port: 1024, Dest Port: 80
        0x00, 0x00, 0x00, 0x01, // Sequence Number
        0x00, 0x00, 0x00, 0x00, // Acknowledgment Number
        0x50, 0x02, 0x20, 0x00, // Header Length, Flags (SYN), Window Size
        0x00, 0x00, 0x00, 0x00, // Checksum, Urgent Pointer
    ]
}

/// Create a return packet (reverse src/dst)
fn create_return_packet(original: &[u8]) -> Vec<u8> {
    let mut return_packet = original.to_vec();
    
    // Swap source and destination IPs
    for i in 0..4 {
        let temp = return_packet[12 + i];
        return_packet[12 + i] = return_packet[16 + i];
        return_packet[16 + i] = temp;
    }
    
    // Swap source and destination ports (if TCP/UDP)
    if return_packet.len() >= 24 && (return_packet[9] == 6 || return_packet[9] == 17) {
        for i in 0..2 {
            let temp = return_packet[20 + i];
            return_packet[20 + i] = return_packet[22 + i];
            return_packet[22 + i] = temp;
        }
    }
    
    return_packet
}

/// Format IP address bytes as dotted decimal
fn format_ip(bytes: &[u8]) -> String {
    format!("{}.{}.{}.{}", bytes[0], bytes[1], bytes[2], bytes[3])
}

/// Print packet information
fn print_packet_info(packet: &[u8]) {
    if packet.len() >= 20 {
        let src_ip = format_ip(&packet[12..16]);
        let dst_ip = format_ip(&packet[16..20]);
        let protocol = match packet[9] {
            1 => "ICMP",
            6 => "TCP",
            17 => "UDP",
            _ => "Other",
        };
        
        println!("   📍 Route: {} → {} ({})", src_ip, dst_ip, protocol);
        
        // Show ports for TCP/UDP
        if packet.len() >= 24 && (packet[9] == 6 || packet[9] == 17) {
            let src_port = u16::from_be_bytes([packet[20], packet[21]]);
            let dst_port = u16::from_be_bytes([packet[22], packet[23]]);
            println!("   🔌 Ports: {} → {}", src_port, dst_port);
        }
    }
}
