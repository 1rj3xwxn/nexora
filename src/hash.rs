//! Hash primitives used by the local ledger.
//!
//! Phase 1 deliberately uses a small fixed-size SHA-256 digest. The byte
//! representation and domain separators are explicit so hashes are stable
//! across machines and are not tied to JSON or Rust's in-memory layout.

use sha2::{Digest, Sha256};

/// A 256-bit cryptographic digest.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub struct Hash([u8; 32]);

impl Hash {
    /// The all-zero value is used only as the predecessor of the genesis block.
    pub const ZERO: Self = Self([0; 32]);

    /// Hashes an exact byte sequence with SHA-256.
    ///
    /// Callers should add a domain separator when the same byte sequence could
    /// represent different kinds of protocol data.
    pub fn digest(bytes: &[u8]) -> Self {
        let digest = Sha256::digest(bytes);
        let mut bytes = [0_u8; 32];
        bytes.copy_from_slice(&digest);
        Self(bytes)
    }

    /// Returns the raw 32-byte digest.
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Formats the digest as 64 lowercase hexadecimal characters.
    pub fn to_hex(self) -> String {
        let mut output = String::with_capacity(64);
        for byte in self.0 {
            use std::fmt::Write;
            // Writing into a String cannot fail.
            write!(&mut output, "{byte:02x}").expect("writing to String cannot fail");
        }
        output
    }
}

impl std::fmt::Debug for Hash {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Hash({})", self.to_hex())
    }
}

impl std::fmt::Display for Hash {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.to_hex())
    }
}

#[cfg(test)]
mod tests {
    use super::Hash;

    #[test]
    fn sha256_digest_is_stable() {
        // Standard SHA-256 test vector for the empty byte string.
        assert_eq!(
            Hash::digest(b"").to_hex(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn different_inputs_produce_different_test_digests() {
        assert_ne!(Hash::digest(b"alpha"), Hash::digest(b"beta"));
    }
}
