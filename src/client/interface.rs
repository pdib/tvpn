//! Network interface discovery and selection utilities
//!
//! This module provides functions to enumerate, filter, and select network interfaces
//! for packet capture operations.

use pcap::{ConnectionStatus, Device, Error};

/// Lists all available network interfaces with filtering options
pub fn list_interfaces() -> Result<(), Error> {
    println!("TVPN Client - Network Interface Discovery");
    println!("==========================================");

    // Get list of all network devices/interfaces
    let devices = Device::list()?;

    if devices.is_empty() {
        println!("No network interfaces found!");
        return Ok(());
    }

    println!("Found {} network interfaces:\n", devices.len());

    // Display each interface with details
    let mut active_count = 0;
    for (_index, device) in devices.iter().enumerate() {
        if !is_connected_and_non_loopback(device) {
            continue;
        }

        active_count += 1;
        println!("Active Interface {}: {}", active_count, device.name);

        // Show description if available (more human-readable)
        if let Some(desc) = &device.desc {
            println!("  Description: {}", desc);
        }

        // Show IP addresses assigned to this interface
        for addr in &device.addresses {
            let addr_str = addr.addr.to_string();
            if addr_str.contains('.') {
                // Focus on IPv4 for simplicity
                println!("  IPv4 Address: {}", addr.addr);
                if let Some(netmask) = addr.netmask {
                    println!("    Netmask: {}", netmask);
                }
            }
        }

        // Show connection status
        println!("  Status: {:?}", device.flags.connection_status);

        // Highlight the most likely internet interface
        if is_likely_internet_interface(device) {
            println!("  🌐 This looks like your main internet connection!");
        }

        println!();
    }

    if active_count == 0 {
        println!("No active network interfaces with real IP addresses found.");
    } else {
        println!("Found {} active network interfaces.", active_count);
    }

    Ok(())
}

/// Finds the best interface for internet traffic capture
// pub fn find_best_interface() -> Result<Device, Error> {
//     let devices = Device::list()?;

//     // First, try to find a likely internet interface
//     for device in &devices {
//         if is_likely_internet_interface(device) {
//             return Ok(device.clone());
//         }
//     }

//     // Fallback: any connected non-loopback interface
//     for device in &devices {
//         if is_connected_and_non_loopback(device) {
//             return Ok(device.clone());
//         }
//     }

//     Err(pcap::Error::TimeoutExpired)
// }

/// Finds an interface by its exact name
pub fn find_interface_by_name(name: &str) -> Result<Device, Error> {
    let devices = Device::list()?;

    devices
        .iter()
        .find(|device| device.name == name)
        .cloned()
        .ok_or_else(|| pcap::Error::TimeoutExpired)
}

/// Checks if a device is connected and has real (non-loopback) IP addresses
pub fn is_connected_and_non_loopback(device: &Device) -> bool {
    // Must have IP addresses assigned
    if device.addresses.is_empty() {
        return false;
    }

    // Must be connected (not disconnected/not applicable)
    if device.flags.connection_status != ConnectionStatus::Connected {
        return false;
    }

    // Must have at least one non-loopback IPv4 address
    let has_real_ipv4 = device.addresses.iter().any(|addr| {
        let addr_str = addr.addr.to_string();
        // Check for real IPv4 addresses (not loopback, not link-local)
        addr_str.contains('.') && // IPv4
        !addr_str.starts_with("127.") && // Not loopback
        !addr_str.starts_with("169.254.") // Not link-local (APIPA)
    });

    has_real_ipv4
}

/// Determines if an interface is likely to be the main internet connection
pub fn is_likely_internet_interface(device: &Device) -> bool {
    // Look for interfaces that have:
    // 1. A real IPv4 address (not link-local)
    // 2. Common interface names/descriptions for ethernet/wifi

    if !is_connected_and_non_loopback(device) {
        return false;
    }

    // Check for common internet interface indicators
    if let Some(desc) = &device.desc {
        let desc_lower = desc.to_lowercase();

        // Ethernet controllers are usually main internet connections
        if desc_lower.contains("ethernet")
            && (desc_lower.contains("realtek")
                || desc_lower.contains("intel")
                || desc_lower.contains("broadcom"))
        {
            return true;
        }

        // WiFi adapters (but not virtual ones)
        if desc_lower.contains("wi-fi")
            && !desc_lower.contains("virtual")
            && !desc_lower.contains("direct")
        {
            return true;
        }
    }

    // Also check for private network IP ranges (192.168.x.x, 10.x.x.x, 172.16-31.x.x)
    // which are common for home/office internet connections
    let has_private_ip = device.addresses.iter().any(|addr| {
        let addr_str = addr.addr.to_string();
        addr_str.starts_with("192.168.")
            || addr_str.starts_with("10.")
            || (addr_str.starts_with("172.")
                && addr_str
                    .split('.')
                    .nth(1)
                    .and_then(|s| s.parse::<u8>().ok())
                    .map(|second_octet| second_octet >= 16 && second_octet <= 31)
                    .unwrap_or(false))
    });

    has_private_ip
}

pub fn get_device_ip4_address(device: &Device) -> Option<String> {
    device
        .addresses
        .iter()
        .find(|addr| addr.addr.to_string().contains('.'))
        .map(|addr| addr.addr.to_string())
}
