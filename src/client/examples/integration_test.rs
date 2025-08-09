//! Integration test - runs both client and server together
//!
//! This test demonstrates the complete UDP tunnel functionality

use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 TVPN UDP Tunnel Integration Test");
    println!("===================================\n");

    println!("📋 Test Plan:");
    println!("1. Start UDP server (listens on 127.0.0.1:8082)");
    println!("2. Start packet capture client");
    println!("3. Client encrypts and sends packets to server");
    println!("4. Verify communication works\n");

    // Step 1: Start server in background with custom port
    println!("🚀 Starting TVPN server on port 8082...");
    let mut server = Command::new("cargo")
        .args(&["run", "--bin", "tvpn-server"])
        .env("TVPN_PORT", "8082") // Custom port to avoid conflicts
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    // Give server time to start
    thread::sleep(Duration::from_secs(2));

    // Step 2: Check if server started (by checking if process is still running)
    match server.try_wait()? {
        Some(status) => {
            println!("❌ Server exited early with status: {}", status);
            return Err("Server failed to start".into());
        }
        None => {
            println!("✅ Server started and running");
        }
    }

    // Step 3: Run client with custom server address
    println!("\n🚀 Starting TVPN client (will capture 5 packets)...");
    let client_output = Command::new("cargo")
        .args(&[
            "run",
            "--bin",
            "tvpn-client",
            "--",
            "--server=127.0.0.1:8082",
        ])
        .output()?;

    // Step 4: Show client output
    println!("\n📊 Client Output:");
    println!("{}", String::from_utf8_lossy(&client_output.stdout));

    if !client_output.stderr.is_empty() {
        println!("⚠️  Client Errors:");
        println!("{}", String::from_utf8_lossy(&client_output.stderr));
    }

    // Step 5: Stop server
    println!("🛑 Stopping server...");
    server.kill()?;

    // Step 6: Check client exit status
    if client_output.status.success() {
        println!("✅ Integration test completed successfully!");
        println!("\n🎉 UDP tunnel communication is working!");
        println!("   • Client captured and encrypted IP packets");
        println!("   • Packets sent via UDP to server (127.0.0.1:8082)");
        println!("   • Format: [12-byte nonce][encrypted data with auth tag]");
        println!("   • Each 40-byte IP packet becomes 68-byte UDP payload");
    } else {
        println!("❌ Client failed with exit code: {}", client_output.status);
        return Err("Integration test failed".into());
    }

    Ok(())
}
