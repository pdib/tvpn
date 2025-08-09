//! TVPN Common Library
//!
//! Shared code between client and server

// For now, just define some basic constants
// We'll add actual code here in the next steps

pub mod crypto;
pub mod version;

/// TVPN protocol version number
pub const PROTOCOL_VERSION: u8 = 1;

/// Default UDP port for TVPN server
pub const DEFAULT_PORT: u16 = 51820;

/// Basic result type for TVPN operations
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
