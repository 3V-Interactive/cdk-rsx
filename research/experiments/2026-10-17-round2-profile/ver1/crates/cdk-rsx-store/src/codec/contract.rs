//! Compile-time identities for the complete declared codec graph.
use sha2_const_stable::Sha256;

pub type ContractId = [u8; 32];

/// Domain-separated, framed SHA-256 construction for static codec contracts.
/// Custom codecs remain trusted declarations of their bytes and references.
#[doc(hidden)]
pub struct ContractHash(Sha256);
impl ContractHash {
    pub const fn codec(domain: &str, schema: u64, maximum: usize, depth: Option<u32>) -> Self {
        let hash = Self(Sha256::new().update(b"icrustmem.contract.v1"))
            .bytes(domain.as_bytes())
            .u64(schema)
            .u64(maximum as u64);
        match depth {
            Some(n) => hash.u64(1).u64(n as u64),
            None => hash.u64(0),
        }
    }
    pub const fn u64(self, value: u64) -> Self {
        Self(self.0.update(&value.to_le_bytes()))
    }
    pub const fn bytes(self, value: &[u8]) -> Self {
        Self(self.u64(value.len() as u64).0.update(value))
    }
    pub const fn child(self, value: ContractId) -> Self {
        Self(self.0.update(&value))
    }
    pub const fn finish(self) -> ContractId {
        self.0.finalize()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn const_sha256_matches_standard_vector() {
        const ACTUAL: ContractId = Sha256::new().update(b"abc").finalize();
        assert_eq!(
            ACTUAL,
            [
                0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
                0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
                0xf2, 0x00, 0x15, 0xad
            ]
        );
    }
}
