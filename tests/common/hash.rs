//! Shared FNV-1a digest helper for the parent acceptance golden checks.

/// FNV-1a 64-bit digest used by the protocol schema golden checks.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}
