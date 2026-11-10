//! Explicit AES-GCM/GCM-SIV optimization candidates; defaults remain upstream.
//!
//! Mode construction follows RustCrypto AES-GCM 0.10.3 / AES-GCM-SIV 0.11.1
//! and their NIST SP 800-38D / RFC 8452 specifications. See provenance/.
//! AES remains the pinned established backend, with portable fixslicing on
//! wasm64. These candidates do not rely on an AES hardware instruction.

use aes::cipher::{BlockCipher, BlockEncrypt, KeyInit, consts::U16, generic_array::GenericArray};
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

use crate::{Error, GHashPrepared64, PolyvalPrepared64, polyval64::Hash64};

struct Gcm<Aes> {
    aes: Aes,
    hash_key: GHashPrepared64,
}

impl<Aes: BlockCipher<BlockSize = U16> + BlockEncrypt> Gcm<Aes> {
    fn from_aes(aes: Aes) -> Self {
        let mut key = [0; 16];
        aes.encrypt_block(GenericArray::from_mut_slice(&mut key));
        let hash_key = GHashPrepared64::new(&key);
        key.zeroize();
        Self { aes, hash_key }
    }

    fn tag(&self, nonce: &[u8; 12], aad: &[u8], body: &[u8]) -> [u8; 16] {
        let mut hash = Hash64::<true>::new(&self.hash_key.0);
        hash.update_padded(aad);
        hash.update_padded(body);
        let mut lengths = [0; 16];
        lengths[..8].copy_from_slice(&((aad.len() as u64) * 8).to_be_bytes());
        lengths[8..].copy_from_slice(&((body.len() as u64) * 8).to_be_bytes());
        hash.update(&lengths);
        let mut tag = hash.finish();
        let mut mask = [0; 16];
        mask[..12].copy_from_slice(nonce);
        mask[15] = 1;
        self.aes
            .encrypt_block(GenericArray::from_mut_slice(&mut mask));
        for (out, byte) in tag.iter_mut().zip(mask) {
            *out ^= byte;
        }
        mask.zeroize();
        tag
    }

    fn crypt(&self, nonce: &[u8; 12], body: &mut [u8]) {
        let mut counter = [0; 16];
        counter[..12].copy_from_slice(nonce);
        counter[15] = 2;
        xor_ctr::<Aes, false>(&self.aes, &counter, body);
    }

    fn seal(&self, nonce: &[u8; 12], aad: &[u8], body: &mut [u8]) -> [u8; 16] {
        self.crypt(nonce, body);
        self.tag(nonce, aad, body)
    }

    fn open(
        &self,
        nonce: &[u8; 12],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), Error> {
        // Authenticate ciphertext before writing any plaintext to the caller.
        if bool::from(self.tag(nonce, aad, body).ct_eq(tag)) {
            self.crypt(nonce, body);
            Ok(())
        } else {
            body.zeroize();
            Err(Error::Authentication)
        }
    }
}

struct Siv<Aes>(Aes);

impl<Aes: BlockCipher<BlockSize = U16> + BlockEncrypt + KeyInit> Siv<Aes> {
    fn record_keys(&self, nonce: &[u8; 12]) -> (Aes, PolyvalPrepared64) {
        // Four / six independent derivation blocks, not four / six separate
        // single-block AES calls. The wasm64 fixslice backend handles four.
        let count = 2 + Aes::key_size() / 8;
        let mut blocks = [aes::Block::default(); 6];
        for (index, block) in blocks[..count].iter_mut().enumerate() {
            block[..4].copy_from_slice(&(index as u32).to_le_bytes());
            block[4..].copy_from_slice(nonce);
        }
        self.0.encrypt_blocks(&mut blocks[..count]);
        let mut mac = [0; 16];
        mac[..8].copy_from_slice(&blocks[0][..8]);
        mac[8..].copy_from_slice(&blocks[1][..8]);
        let hash = PolyvalPrepared64::new(&mac);
        let mut key = aes::cipher::Key::<Aes>::default();
        for (out, block) in key.chunks_exact_mut(8).zip(&blocks[2..count]) {
            out.copy_from_slice(&block[..8]);
        }
        let aes = Aes::new(&key);
        key.as_mut_slice().zeroize();
        mac.zeroize();
        for block in &mut blocks {
            block.as_mut_slice().zeroize();
        }
        (aes, hash)
    }

    fn seal(&self, nonce: &[u8; 12], aad: &[u8], body: &mut [u8]) -> [u8; 16] {
        let (aes, hash_key) = self.record_keys(nonce);
        let mut hash = Hash64::<false>::new(&hash_key);
        hash.update_padded(aad);
        hash.update_padded(body);
        let tag = siv_tag(&aes, hash, nonce, aad.len(), body.len());
        let mut counter = tag;
        counter[15] |= 0x80;
        xor_ctr::<Aes, true>(&aes, &counter, body);
        tag
    }

    fn open(
        &self,
        nonce: &[u8; 12],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), Error> {
        let (aes, hash_key) = self.record_keys(nonce);
        let mut hash = Hash64::<false>::new(&hash_key);
        hash.update_padded(aad);
        let mut counter = *tag;
        counter[15] |= 0x80;
        xor_ctr::<Aes, true>(&aes, &counter, body);
        hash.update_padded(body);
        let expected = siv_tag(&aes, hash, nonce, aad.len(), body.len());
        if bool::from(expected.ct_eq(tag)) {
            Ok(())
        } else {
            // The wrapper contract requires a cleared body. Avoid upstream's
            // second CTR pass that restores ciphertext before the wrapper wipe.
            body.zeroize();
            Err(Error::Authentication)
        }
    }
}

fn siv_tag<Aes: BlockCipher<BlockSize = U16> + BlockEncrypt>(
    aes: &Aes,
    mut hash: Hash64<'_, false>,
    nonce: &[u8; 12],
    aad_len: usize,
    body_len: usize,
) -> [u8; 16] {
    let mut lengths = [0; 16];
    lengths[..8].copy_from_slice(&((aad_len as u64) * 8).to_le_bytes());
    lengths[8..].copy_from_slice(&((body_len as u64) * 8).to_le_bytes());
    hash.update(&lengths);
    let mut tag = hash.finish();
    for (out, byte) in tag[..12].iter_mut().zip(nonce) {
        *out ^= *byte;
    }
    tag[15] &= 0x7f;
    aes.encrypt_block(GenericArray::from_mut_slice(&mut tag));
    tag
}

/// Four counter blocks of stack scratch. Counters wrap exactly as specified by
/// GCM's inc32 or GCM-SIV's little-endian counter; length preflight bounds use.
fn xor_ctr<Aes: BlockCipher<BlockSize = U16> + BlockEncrypt, const LITTLE: bool>(
    aes: &Aes,
    initial: &[u8; 16],
    body: &mut [u8],
) {
    let mut blocks = [aes::Block::default(); 4];
    let mut counter = if LITTLE {
        u32::from_le_bytes(initial[..4].try_into().expect("counter"))
    } else {
        u32::from_be_bytes(initial[12..].try_into().expect("counter"))
    };
    for chunk in body.chunks_mut(64) {
        let count = chunk.len().div_ceil(16);
        for block in &mut blocks[..count] {
            block.copy_from_slice(initial);
            if LITTLE {
                block[..4].copy_from_slice(&counter.to_le_bytes());
            } else {
                block[12..].copy_from_slice(&counter.to_be_bytes());
            }
            counter = counter.wrapping_add(1);
        }
        aes.encrypt_blocks(&mut blocks[..count]);
        for (out, mask) in chunk.iter_mut().zip(blocks[..count].iter().flatten()) {
            *out ^= *mask;
        }
    }
    for block in &mut blocks {
        block.as_mut_slice().zeroize();
    }
}

macro_rules! candidate {
    ($name:ident, $aes:ty, $mode:ident, $reference:ty, $bytes:expr) => {
        pub struct $name($mode<$aes>);
        impl $name {
            pub const MAX_BODY_BYTES: u64 = <$reference>::MAX_BODY_BYTES;
            pub const MAX_AAD_BYTES: u64 = <$reference>::MAX_AAD_BYTES;

            pub const fn validate_lengths(body: u128, aad: u128) -> Result<(), Error> {
                <$reference>::validate_lengths(body, aad)
            }

            pub fn new(key: &[u8; $bytes]) -> Self {
                Self($mode::from_aes(<$aes>::new(key.into())))
            }

            pub fn seal(
                &self,
                nonce: &[u8; 12],
                aad: &[u8],
                body: &mut [u8],
            ) -> Result<[u8; 16], Error> {
                Self::validate_lengths(body.len() as u128, aad.len() as u128)?;
                Ok(self.0.seal(nonce, aad, body))
            }

            /// Length failures leave the body untouched; authentication
            /// failures clear it. Plaintext is available only after success.
            pub fn open(
                &self,
                nonce: &[u8; 12],
                aad: &[u8],
                body: &mut [u8],
                tag: &[u8; 16],
            ) -> Result<(), Error> {
                Self::validate_lengths(body.len() as u128, aad.len() as u128)?;
                self.0.open(nonce, aad, body, tag)
            }
        }
    };
}

impl<Aes> Siv<Aes> {
    fn from_aes(aes: Aes) -> Self {
        Self(aes)
    }
}

candidate!(
    Aes128GcmPrepared64,
    aes::Aes128Enc,
    Gcm,
    crate::Aes128Gcm,
    16
);
candidate!(
    Aes256GcmPrepared64,
    aes::Aes256Enc,
    Gcm,
    crate::Aes256Gcm,
    32
);
candidate!(
    Aes128GcmSivBatched,
    aes::Aes128Enc,
    Siv,
    crate::Aes128GcmSiv,
    16
);
candidate!(
    Aes256GcmSivBatched,
    aes::Aes256Enc,
    Siv,
    crate::Aes256GcmSiv,
    32
);

#[cfg(test)]
mod tests;
