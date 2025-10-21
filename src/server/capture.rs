//! Server-side packet capture for return traffic
//!
//! Captures packets destined for VPN clients and routes them back through the tunnel

use pcap::{Active, Capture, Device};
use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};

pub struct ReturnTrafficCapture {
    capture: Option<Capture<Active>>,
    client_routes: Arc<Mutex<HashMap<Ipv4Addr, SocketAddr>>>, // Maps client IP -> client UDP address
    last_client_count: usize, // Track when clients change for filter updates
}

impl ReturnTrafficCapture {
    pub fn new(
        client_routes: Arc<Mutex<HashMap<Ipv4Addr, SocketAddr>>>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(ReturnTrafficCapture {
            capture: None,
            client_routes,
            last_client_count: 0,
        })
    }

    /// Register a client's real IP address and their UDP tunnel address
    #[allow(dead_code)]
    pub fn register_client(&self, client_ip: Ipv4Addr, tunnel_addr: SocketAddr) {
        let mut routes = self.client_routes.lock().unwrap();
        routes.insert(client_ip, tunnel_addr);
        println!(
            "📝 Registered client route: {} -> {}",
            client_ip, tunnel_addr
        );
    }

    /// Remove a client from the routing table
    #[allow(dead_code)]
    pub fn unregister_client(&self, client_ip: &Ipv4Addr) {
        let mut routes = self.client_routes.lock().unwrap();
        if routes.remove(client_ip).is_some() {
            println!("🗑️  Unregistered client route: {}", client_ip);
        }
    }

    /// Start capturing return traffic for registered clients
    pub fn start_capture(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // List available devices for debugging
        let devices = Device::list()?;
        println!("📡 Available network devices:");
        for device in &devices {
            let flags = if device.flags.is_up() { "UP" } else { "DOWN" };
            let running = if device.flags.is_running() {
                ", RUNNING"
            } else {
                ""
            };
            let loopback = if device.flags.is_loopback() {
                ", LOOPBACK"
            } else {
                ""
            };
            println!(
                "  - {} ({}) [{}{}{}]",
                device.name,
                device.desc.as_deref().unwrap_or("no description"),
                flags,
                running,
                loopback
            );
        }

        // Find the loopback interface since our routes send return traffic to 'lo'
        let device = devices
            .iter()
            .find(|d| d.name == "eth0" || d.desc.as_deref().unwrap_or("").contains("Loopback"))
            .cloned()
            .or_else(|| {
                println!("⚠️  Loopback device not found, trying default device");
                Device::lookup().ok().flatten()
            })
            .or_else(|| {
                println!("⚠️  No default device found, using first available");
                devices.into_iter().next()
            })
            .ok_or("No network devices available")?;

        println!("🔍 Starting return traffic capture on: {}", device.name);
        if let Some(desc) = &device.desc {
            println!("   Description: {}", desc);
        }

        // Open capture session
        let mut cap = Capture::from_device(device.clone())?
            .promisc(true)
            .snaplen(65535)
            .timeout(1000)
            .open()?;

        // Start with a debug filter to see all traffic initially
        println!("🐛 Debug mode: Starting with wide filter to see available traffic");
        cap.filter("ip", true)?;
        println!("🔧 Initial BPF filter: ip (captures all IPv4 traffic for debugging)");

        self.capture = Some(cap);
        println!(
            "✅ Return traffic capture ready on interface: {}",
            device.name
        );

        Ok(())
    }

    /// Process captured return traffic packets
    pub fn process_return_traffic<F>(
        &mut self,
        mut packet_handler: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnMut(&[u8], SocketAddr) -> Result<(), Box<dyn std::error::Error>>,
    {
        let capture = self
            .capture
            .as_mut()
            .ok_or("Capture not initialized. Call start_capture() first.")?;

        let routes = Arc::clone(&self.client_routes);

        loop {
            // Check if client count has changed and update filter if needed
            //
            // The BPF filter captures return traffic destined for registered client IPs.
            // Example: if client 192.168.1.100 is registered, we capture packets like:
            //   - 8.8.8.8 → 192.168.1.100 (DNS response to client)
            //   - 93.184.216.34 → 192.168.1.100 (HTTP response to client)
            //
            // We do NOT capture:
            //   - Packets not destined for any registered client IP
            //   - 192.168.1.100 → 8.8.8.8 (outbound, handled by forwarding)
            let current_client_count = {
                let routes = routes.lock().unwrap();
                routes.len()
            };

            if current_client_count != self.last_client_count {
                println!(
                    "🔄 Client count changed: {} → {}",
                    self.last_client_count, current_client_count
                );

                // Update BPF filter for return traffic capture
                let routes_guard = routes.lock().unwrap();
                if routes_guard.is_empty() {
                    // No clients registered - capture nothing to save CPU
                    capture.filter("host 0.0.0.0", true)?;
                    println!("🔧 BPF filter updated: No clients (disabled)");
                } else {
                    // Build filter to capture return traffic for all registered client IPs
                    // Filter format: "ip and (dst host IP1 or dst host IP2 or ...)"
                    let client_ips: Vec<String> = routes_guard
                        .keys()
                        .map(|ip| format!("dst host {}", ip))
                        .collect();
                    let filter = format!("ip and ({})", client_ips.join(" or "));
                    capture.filter(&filter, true)?;
                    println!("🔧 BPF filter updated: {}", filter);
                    println!(
                        "   Will capture return traffic destined for {} client(s)",
                        routes_guard.len()
                    );
                }
                drop(routes_guard);

                self.last_client_count = current_client_count;
            }

            // Skip processing packets if no clients are registered.
            if current_client_count == 0 {
                continue;
            }

            // println!(
            //     "🔍 Processing packet for {} client(s)",
            //     current_client_count
            // );

            match capture.next_packet() {
                Ok(packet) => {
                    // Extract IPv4 packet from Ethernet frame
                    if packet.data.len() < 14 {
                        continue; // Too short for Ethernet header
                    }

                    // Check if it's IPv4 (EtherType 0x0800)
                    let ethertype = u16::from_be_bytes([packet.data[12], packet.data[13]]);
                    if ethertype != 0x0800 {
                        println!("🔍 Skipping non-IPv4 packet: EtherType 0x{:04x}", ethertype);
                        continue; // Not IPv4
                    }

                    let ip_packet = &packet.data[14..]; // Skip Ethernet header
                    if ip_packet.len() < 20 {
                        println!("🔍 Skipping short IPv4 packet: {} bytes", ip_packet.len());
                        continue; // Too short for IPv4 header
                    }

                    // Extract source and destination IPs for debugging
                    let src_ip =
                        Ipv4Addr::new(ip_packet[12], ip_packet[13], ip_packet[14], ip_packet[15]);
                    let dst_ip =
                        Ipv4Addr::new(ip_packet[16], ip_packet[17], ip_packet[18], ip_packet[19]);
                    let protocol = ip_packet[9];
                    let protocol_name = match protocol {
                        1 => "ICMP",
                        6 => "TCP",
                        17 => "UDP",
                        _ => "Other",
                    };

                    // println!(
                    //     "🔍 Captured packet: {} → {} ({})",
                    //     src_ip, dst_ip, protocol_name
                    // );

                    // Check if this packet is destined for one of our clients
                    //
                    // IMPORTANT: Linux NAT connection tracking makes this work!
                    //
                    // Example flow:
                    // 1. Client sends: 192.168.1.100 → 8.8.8.8 (we inject this)
                    // 2. Linux NAT: 4.190.168.64 → 8.8.8.8 (automatic outbound translation)
                    // 3. Internet responds: 8.8.8.8 → 4.190.168.64 (to server's public IP)
                    // 4. Linux NAT: 8.8.8.8 → 192.168.1.100 (automatic return translation via conntrack)
                    // 5. We capture: dst host 192.168.1.100 (Linux delivered it with original client IP)
                    //
                    // This works because Linux connection tracking remembers the original
                    // client IP and automatically reverses the NAT translation for return traffic.
                    let routes_guard = routes.lock().unwrap();
                    if let Some(&tunnel_addr) = routes_guard.get(&dst_ip) {
                        // This packet should be sent back to the client!
                        println!(
                            "✅ Found matching client route: {} → {}",
                            dst_ip, tunnel_addr
                        );
                        drop(routes_guard); // Release lock before calling handler

                        if let Err(e) = packet_handler(ip_packet, tunnel_addr) {
                            println!("❌ Error processing return packet: {}", e);
                        }
                    } else {
                        // No matching client route found
                        if !routes_guard.is_empty() {
                            // println!(
                            //     "⚠️  No route for destination {}, registered clients: {:?}",
                            //     dst_ip,
                            //     routes_guard.keys().collect::<Vec<_>>()
                            // );
                        }
                        drop(routes_guard);
                    }
                }
                Err(pcap::Error::TimeoutExpired) => {
                    // Normal timeout, but let's log it for debugging
                    use std::sync::atomic::{AtomicU32, Ordering};
                    static TIMEOUT_COUNT: AtomicU32 = AtomicU32::new(0);

                    let count = TIMEOUT_COUNT.fetch_add(1, Ordering::Relaxed);
                    if count % 10 == 0 {
                        println!("🔍 Capture timeout #{} (no packets captured)", count + 1);
                        let routes = routes.lock().unwrap();
                        if !routes.is_empty() {
                            println!(
                                "   Registered clients: {:?}",
                                routes.keys().collect::<Vec<_>>()
                            );
                            println!(
                                "   Current BPF filter should capture return traffic for these IPs"
                            );
                        } else {
                            println!("   No clients registered yet");
                        }
                    }
                    continue;
                }
                Err(e) => {
                    println!("❌ Capture error: {}", e);
                    break;
                }
            }
        }

        Ok(())
    }

    /// Get current client count
    #[allow(dead_code)]
    pub fn client_count(&self) -> usize {
        self.client_routes.lock().unwrap().len()
    }

    /// List all registered clients
    #[allow(dead_code)]
    pub fn list_clients(&self) -> Vec<(Ipv4Addr, SocketAddr)> {
        self.client_routes
            .lock()
            .unwrap()
            .iter()
            .map(|(&ip, &addr)| (ip, addr))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_registration() {
        let client_routes = Arc::new(Mutex::new(HashMap::new()));
        let capture = ReturnTrafficCapture::new(client_routes.clone()).unwrap();

        let client_ip = "192.168.1.100".parse().unwrap();
        let tunnel_addr = "127.0.0.1:12345".parse().unwrap();

        capture.register_client(client_ip, tunnel_addr);
        assert_eq!(capture.client_count(), 1);

        let clients = capture.list_clients();
        assert_eq!(clients.len(), 1);
        assert_eq!(clients[0], (client_ip, tunnel_addr));

        capture.unregister_client(&client_ip);
        assert_eq!(capture.client_count(), 0);
    }

    #[test]
    fn test_dynamic_filter_updates() {
        let client_routes = Arc::new(Mutex::new(HashMap::new()));
        let capture = ReturnTrafficCapture::new(client_routes.clone()).unwrap();

        // Initially no clients
        assert_eq!(capture.last_client_count, 0);

        // Simulate client registration by adding to shared routes
        {
            let mut routes = client_routes.lock().unwrap();
            routes.insert(
                "192.168.1.100".parse().unwrap(),
                "127.0.0.1:12345".parse().unwrap(),
            );
        }

        // The client count should be detected as changed
        let current_count = client_routes.lock().unwrap().len();
        assert_eq!(current_count, 1);
        assert_ne!(current_count, capture.last_client_count);
    }
}
