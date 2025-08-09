// Build script to configure pcap library linking for both Windows and Linux
// and to inject build-time metadata (git sha, build time, target, profile).

use std::env;

include!("../common/version.rs");

fn main() {
    // Get git SHA from environment variable first (set by deployment script)
    // or fall back to running git command directly
    let git_sha = std::env::var("GIT_SHA")
        .unwrap_or_else(|_| get_git_sha());
    
    let build_time = current_time_formatted();

    // Target triple and build profile from Cargo-provided env
    let target_triple = env::var("TARGET").unwrap_or_else(|_| "unknown".to_string());
    let build_profile = env::var("PROFILE").unwrap_or_else(|_| "unknown".to_string());

    println!("cargo:rustc-env=GIT_SHA={}", git_sha);
    println!("cargo:rustc-env=BUILD_TIME={}", build_time);
    println!("cargo:rustc-env=TARGET_TRIPLE={}", target_triple);
    println!("cargo:rustc-env=BUILD_PROFILE={}", build_profile);

    // Platform-specific pcap library configuration
    if cfg!(target_os = "windows") {
        // Windows: Use Npcap SDK
        println!(
            "cargo:rustc-link-search=native=C:\\Program Files\\Npcap\\npcap-sdk-1.15\\Lib\\x64"
        );
        println!("cargo:rustc-link-lib=wpcap");
        println!("cargo:rustc-link-lib=Packet");
        println!("cargo:warning=Windows build: Using Npcap SDK");
    } else if cfg!(target_os = "linux") {
        // Linux: Use system libpcap (installed via package manager)
        println!("cargo:rustc-link-lib=pcap");
        println!("cargo:warning=Linux build: Using system libpcap");

        // Common locations for libpcap on different Linux distributions
        let libpcap_paths = [
            "/usr/lib/x86_64-linux-gnu", // Ubuntu/Debian
            "/usr/lib64",                // RHEL/CentOS/Fedora
            "/usr/lib",                  // Generic
            "/lib/x86_64-linux-gnu",     // Alternative Ubuntu/Debian
        ];

        for path in &libpcap_paths {
            println!("cargo:rustc-link-search=native={}", path);
        }
    } else if cfg!(target_os = "macos") {
        // macOS: Use system libpcap (should be available by default)
        println!("cargo:rustc-link-lib=pcap");
        println!("cargo:warning=macOS build: Using system libpcap");
    } else {
        // Other Unix-like systems
        println!("cargo:rustc-link-lib=pcap");
        println!("cargo:warning=Unix build: Using system libpcap");
    }

    // Tell cargo to re-run this build script if it changes
    println!("cargo:rerun-if-changed=build.rs");
}
