//! Cryptographic utilities for TVPN
//!
//! Provides AES-256-GCM encryption/decryption for IP packet tunneling
//! Used by both client and server for consistent encryption

use aes_gcm::aead::{Aead, Key, Nonce};
use aes_gcm::{Aes256Gcm, KeyInit};
use rand::{thread_rng, RngCore};
use sha2::{Digest, Sha256};

/// Encryption/decryption context for TVPN packets
///
/// Uses AES-256-GCM for authenticated encryption with:
/// - 256-bit keys derived from PSK using SHA-256
/// - 96-bit (12-byte) random nonces per packet
/// - 128-bit (16-byte) authentication tags
pub struct TvpnCrypto {
    cipher: Aes256Gcm,
}

impl TvpnCrypto {
    /// Create new crypto context from pre-shared key
    ///
    /// The PSK is hashed with SHA-256 along with a salt to derive
    /// a 256-bit AES key. This ensures the same PSK produces the
    /// same key on both client and server.
    pub fn new(psk: &str) -> Self {
        // Derive 256-bit key from PSK using SHA-256
        let mut hasher = Sha256::new();
        Digest::update(&mut hasher, psk.as_bytes());
        Digest::update(&mut hasher, b"TVPN-DATA-KEY"); // Salt for key derivation
        let key_bytes = hasher.finalize();

        let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
        let cipher = Aes256Gcm::new(key);

        Self { cipher }
    }

    /// Encrypt an IP packet for tunneling
    ///
    /// Returns: (nonce, encrypted_data) - both needed for decryption
    /// The encrypted_data includes a 16-byte authentication tag
    pub fn encrypt_packet(
        &self,
        ip_packet: &[u8],
    ) -> Result<(Vec<u8>, Vec<u8>), Box<dyn std::error::Error>> {
        // Generate random 96-bit (12-byte) nonce
        let mut nonce_bytes = [0u8; 12];
        thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::<Aes256Gcm>::from_slice(&nonce_bytes);

        // Encrypt the data (this returns a new buffer with the auth tag)
        let encrypted_data = self
            .cipher
            .encrypt(nonce, ip_packet)
            .map_err(|e| format!("Encryption failed: {}", e))?;

        Ok((nonce_bytes.to_vec(), encrypted_data))
    }

    /// Decrypt a tunneled packet
    ///
    /// Takes nonce and encrypted data separately, returns original IP packet
    pub fn decrypt_packet(
        &self,
        nonce: &[u8],
        encrypted_data: &[u8],
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        if nonce.len() != 12 {
            return Err("Invalid nonce length".into());
        }

        let nonce = Nonce::<Aes256Gcm>::from_slice(nonce);

        // Decrypt the data (verifies and removes auth tag)
        let decrypted_data = self
            .cipher
            .decrypt(nonce, encrypted_data)
            .map_err(|e| format!("Decryption failed: {}", e))?;

        Ok(decrypted_data)
    }

    /// Decrypt a complete tunneled packet (convenience method)
    ///
    /// Input format: [12-byte nonce][encrypted data with auth tag]
    /// Returns: original IP packet data
    pub fn decrypt_tunneled_packet(
        &self,
        packet_data: &[u8],
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        if packet_data.len() < 12 {
            return Err("Packet too small - missing nonce".into());
        }

        // Split nonce and encrypted data
        let nonce = &packet_data[..12];
        let encrypted_data = &packet_data[12..];

        if encrypted_data.is_empty() {
            return Err("No encrypted data in packet".into());
        }

        // Decrypt using the separate method
        self.decrypt_packet(nonce, encrypted_data)
    }

    /// Encrypt packet into complete tunnel format (convenience method)
    ///
    /// Returns: [12-byte nonce][encrypted data with auth tag]
    pub fn encrypt_to_tunnel_packet(
        &self,
        ip_packet: &[u8],
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let (nonce, encrypted_data) = self.encrypt_packet(ip_packet)?;

        // Combine nonce + encrypted data
        let mut result = Vec::with_capacity(nonce.len() + encrypted_data.len());
        result.extend_from_slice(&nonce);
        result.extend_from_slice(&encrypted_data);

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let crypto = TvpnCrypto::new("test-psk");
        let original_data = b"Hello, World!";

        let (nonce, encrypted) = crypto.encrypt_packet(original_data).unwrap();
        let decrypted = crypto.decrypt_packet(&nonce, &encrypted).unwrap();

        assert_eq!(original_data, &decrypted[..]);
    }

    #[test]
    fn test_tunnel_packet_roundtrip() {
        let crypto = TvpnCrypto::new("test-psk");
        let original_data = b"IP packet data";

        let tunneled = crypto.encrypt_to_tunnel_packet(original_data).unwrap();
        let decrypted = crypto.decrypt_tunneled_packet(&tunneled).unwrap();

        assert_eq!(original_data, &decrypted[..]);
    }

    #[test]
    fn test_different_nonces() {
        let crypto = TvpnCrypto::new("test-psk");
        let data = b"same data";

        let (nonce1, encrypted1) = crypto.encrypt_packet(data).unwrap();
        let (nonce2, encrypted2) = crypto.encrypt_packet(data).unwrap();

        // Nonces should be different
        assert_ne!(nonce1, nonce2);
        // Encrypted data should be different due to different nonces
        assert_ne!(encrypted1, encrypted2);

        // But both should decrypt to the same original data
        let decrypted1 = crypto.decrypt_packet(&nonce1, &encrypted1).unwrap();
        let decrypted2 = crypto.decrypt_packet(&nonce2, &encrypted2).unwrap();
        assert_eq!(decrypted1, decrypted2);
        assert_eq!(data, &decrypted1[..]);
    }
}
