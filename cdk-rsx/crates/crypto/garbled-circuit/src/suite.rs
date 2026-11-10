//! Stable public identity for the exact checked-in descriptor bytes.
pub const DESCRIPTOR: &str = include_str!("../suite.txt");

/// BLAKE3 of canonical UTF-8, including the final newline. This identifies a
/// construction; it is neither authentication nor a protocol security proof.
pub fn id() -> [u8; 32] {
    *blake3::hash(DESCRIPTOR.as_bytes()).as_bytes()
}

#[cfg(test)]
mod tests {
    #[test]
    fn checked_in_descriptor_is_canonical_utf8() {
        assert!(super::DESCRIPTOR.is_ascii());
        assert!(super::DESCRIPTOR.ends_with('\n'));
        assert!(!super::DESCRIPTOR.contains('\r'));
    }
}
