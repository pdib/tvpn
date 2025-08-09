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
}

impl ReturnTrafficCapture {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(ReturnTrafficCapture {
            capture: None,
            client_routes: Arc::new(Mutex::new(HashMap::new())),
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
        // Find the default network interface
        let device = Device::lookup()?.unwrap_or_else(|| {
            println!("⚠️  No default device found, using first available");
            Device::list().unwrap().into_iter().next().unwrap()
        });

        println!("🔍 Starting return traffic capture on: {}", device.name);
        if let Some(desc) = &device.desc {
            println!("   Description: {}", desc);
        }

        // Open capture session
        let mut cap = Capture::from_device(device)?
            .promisc(true)
            .snaplen(65535)
            .timeout(1000)
            .open()?;

        // Apply BPF filter for return traffic to our clients
        // We'll build this dynamically based on registered clients
        self.update_bpf_filter(&mut cap)?;

        self.capture = Some(cap);
        println!("✅ Return traffic capture ready!");

        Ok(())
    }

    /// Update BPF filter based on currently registered clients
    fn update_bpf_filter(
        &self,
        cap: &mut Capture<Active>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let routes = self.client_routes.lock().unwrap();

        if routes.is_empty() {
            // No clients registered yet, use a filter that matches nothing
            cap.filter("host 0.0.0.0", true)?;
            println!("🔧 BPF filter: No clients (disabled)");
            return Ok(());
        }

        // Build filter for all registered client IPs
        let client_ips: Vec<String> = routes.keys().map(|ip| format!("dst host {}", ip)).collect();

        let filter = format!("ip and ({})", client_ips.join(" or "));
        cap.filter(&filter, true)?;
        println!("🔧 BPF filter: {}", filter);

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
            match capture.next_packet() {
                Ok(packet) => {
                    // Extract IPv4 packet from Ethernet frame
                    if packet.data.len() < 14 {
                        continue; // Too short for Ethernet header
                    }

                    // Check if it's IPv4 (EtherType 0x0800)
                    let ethertype = u16::from_be_bytes([packet.data[12], packet.data[13]]);
                    if ethertype != 0x0800 {
                        continue; // Not IPv4
                    }

                    let ip_packet = &packet.data[14..]; // Skip Ethernet header
                    if ip_packet.len() < 20 {
                        continue; // Too short for IPv4 header
                    }

                    // Extract destination IP
                    let dst_ip =
                        Ipv4Addr::new(ip_packet[16], ip_packet[17], ip_packet[18], ip_packet[19]);

                    // Check if this packet is destined for one of our clients
                    let routes_guard = routes.lock().unwrap();
                    if let Some(&tunnel_addr) = routes_guard.get(&dst_ip) {
                        // This packet should be sent back to the client!
                        drop(routes_guard); // Release lock before calling handler

                        if let Err(e) = packet_handler(ip_packet, tunnel_addr) {
                            println!("❌ Error processing return packet: {}", e);
                        }
                    }
                }
                Err(pcap::Error::TimeoutExpired) => {
                    // Normal timeout, continue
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
        let capture = ReturnTrafficCapture::new().unwrap();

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
}
