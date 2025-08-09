// Build script to configure pcap library linking on Windows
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

    // Tell Rust where to find the Npcap SDK libraries (x64 version)
    println!("cargo:rustc-link-search=native=C:\\Program Files\\Npcap\\npcap-sdk-1.15\\Lib\\x64");

    // On Windows, we need both wpcap and Packet libraries
    println!("cargo:rustc-link-lib=wpcap");
    println!("cargo:rustc-link-lib=Packet");

    // Tell cargo to re-run this build script if it changes
    println!("cargo:rerun-if-changed=build.rs");
}
