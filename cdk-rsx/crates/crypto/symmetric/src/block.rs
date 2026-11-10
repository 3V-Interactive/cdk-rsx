use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit, generic_array::GenericArray};
use poly1305::universal_hash::UniversalHash;
use subtle::ConstantTimeEq;

macro_rules! aes_key {
    ($name:ident, $inner:ty, $bytes:expr) => {
        pub struct $name($inner);
        impl $name {
            pub fn new(key: &[u8; $bytes]) -> Self {
                Self(<$inner>::new(key.into()))
            }
            pub fn encrypt(&self, block: &mut [u8; 16]) {
                self.0.encrypt_block(GenericArray::from_mut_slice(block));
            }
            pub fn decrypt(&self, block: &mut [u8; 16]) {
                self.0.decrypt_block(GenericArray::from_mut_slice(block));
            }
            /// Borrows the input as upstream byte blocks, preserving its parallel backend.
            pub fn encrypt_blocks(&self, blocks: &mut [[u8; 16]]) {
                const {
                    assert!(core::mem::size_of::<aes::Block>() == 16);
                    assert!(core::mem::align_of::<aes::Block>() == 1);
                }
                // The pinned GenericArray byte-block representation is 16 bytes, alignment one.
                let blocks = unsafe {
                    core::slice::from_raw_parts_mut(
                        blocks.as_mut_ptr().cast::<aes::Block>(),
                        blocks.len(),
                    )
                };
                self.0.encrypt_blocks(blocks);
            }
        }
    };
}
aes_key!(Aes128Key, aes::Aes128, 16);
aes_key!(Aes256Key, aes::Aes256, 32);

/// Key-equivalent context. Poly1305 keys must be one-time keys, including reuse
/// of this object: each independent message requires a newly derived key.
pub struct Poly1305Key(poly1305::Poly1305);
impl Poly1305Key {
    pub fn new(key: &[u8; 32]) -> Self {
        Self(poly1305::Poly1305::new(key.into()))
    }
    pub fn tag(&self, message: &[u8]) -> [u8; 16] {
        self.0.clone().compute_unpadded(message).into()
    }
    pub fn verify(&self, message: &[u8], tag: &[u8; 16]) -> bool {
        bool::from(self.tag(message).ct_eq(tag))
    }
}
pub fn poly1305_tag(key: &[u8; 32], message: &[u8]) -> [u8; 16] {
    Poly1305Key::new(key).tag(message)
}

/// Raw universal hash over complete 16-byte blocks; no AEAD framing/padding.
pub fn polyval(key: &[u8; 16], blocks: &[[u8; 16]]) -> [u8; 16] {
    let mut hash = polyval::Polyval::new(key.into());
    for block in blocks {
        hash.update(core::slice::from_ref(GenericArray::from_slice(block)));
    }
    hash.finalize().into()
}
pub fn ghash(key: &[u8; 16], blocks: &[[u8; 16]]) -> [u8; 16] {
    let mut hash = ghash::GHash::new(key.into());
    for block in blocks {
        hash.update(core::slice::from_ref(GenericArray::from_slice(block)));
    }
    hash.finalize().into()
}
