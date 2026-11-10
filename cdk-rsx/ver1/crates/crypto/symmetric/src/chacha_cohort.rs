//! Standard ChaCha20-Poly1305 opens grouped across independent records.
//! Explicit candidates: every tag is fully checked before its plaintext is
//! written. No key/nonce policy or ambient randomness is supplied here.
use crate::{ChaCha20Poly1305Wide, ChaChaBackend, Error};
#[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

mod poly2;
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
mod simd;

pub struct ChaChaOpenRecord<'a> {
    pub nonce: &'a [u8; 12],
    pub aad: &'a [u8],
    pub body: &'a mut [u8],
    pub tag: &'a [u8; 16],
}

#[derive(Clone, Copy)]
pub enum ChaChaKeySet<'a> {
    Shared(&'a [u8; 32]),
    Distinct(&'a [[u8; 32]]),
}
impl ChaChaKeySet<'_> {
    fn at(&self, index: usize) -> &[u8; 32] {
        match self {
            Self::Shared(key) => key,
            Self::Distinct(keys) => &keys[index],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChaChaCohortBackend {
    /// Parallel block-zero and payload ChaCha; scalar widened Poly1305.
    Simd4,
    /// Parallel block-zero/payload ChaCha plus two-record SIMD Poly1305.
    Simd4Poly2,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChaChaCohortError {
    RecordCount,
    MessageTooLong,
}

/// Validates every count and length before mutation. One verdict is written for
/// each record; authentication failures clear that complete body. Equal-size
/// groups of four use the parallel candidate. Ragged groups and trailing 1..3
/// records use the independently qualified per-record path.
///
/// Uniform SIMD groups share key words decoded inside this call. A fallback
/// group constructs its shared context lazily. Distinct-key preparation is
/// performed for every group, including when callers repeat an earlier tuple.
pub fn chachapoly_open_cohort(
    keys: ChaChaKeySet<'_>,
    records: &mut [ChaChaOpenRecord<'_>],
    verdicts: &mut [Result<(), Error>],
    backend: ChaChaCohortBackend,
) -> Result<(), ChaChaCohortError> {
    if verdicts.len() != records.len()
        || matches!(keys, ChaChaKeySet::Distinct(k) if k.len() != records.len())
    {
        return Err(ChaChaCohortError::RecordCount);
    }
    for record in records.iter() {
        ChaCha20Poly1305Wide::validate_lengths(record.body.len() as u128, record.aad.len() as u128)
            .map_err(|_| ChaChaCohortError::MessageTooLong)?;
    }
    let mut shared_words = match keys {
        ChaChaKeySet::Shared(key) => Some(core::array::from_fn::<_, 8, _>(|i| {
            u32::from_le_bytes(key[i * 4..i * 4 + 4].try_into().expect("key word"))
        })),
        ChaChaKeySet::Distinct(_) => None,
    };
    let mut common = None;
    for (group, (records, results)) in records
        .chunks_mut(4)
        .zip(verdicts.chunks_mut(4))
        .enumerate()
    {
        let base = group * 4;
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        if records.len() == 4
            && records.iter().all(|r| {
                r.body.len() == records[0].body.len() && r.aad.len() == records[0].aad.len()
            })
        {
            let group_keys = core::array::from_fn(|i| keys.at(base + i));
            unsafe { simd::open4(group_keys, shared_words.as_ref(), records, results, backend) };
            continue;
        }
        // Native hosts execute the paired arithmetic with scalar vector lanes.
        // Actual SIMD execution remains an installed-Wasm qualification.
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        if backend == ChaChaCohortBackend::Simd4Poly2 && records.len() == 4 {
            for pair in 0..2 {
                let mut poly_keys = [[0; 32]; 2];
                for (lane, output) in poly_keys.iter_mut().enumerate() {
                    let index = pair * 2 + lane;
                    let mut block =
                        crate::chacha20_block(keys.at(base + index), records[index].nonce, 0);
                    output.copy_from_slice(&block[..32]);
                    block.zeroize();
                }
                let index = pair * 2;
                let tags = poly2::tags(
                    &poly_keys,
                    [records[index].aad, records[index + 1].aad],
                    [records[index].body, records[index + 1].body],
                );
                for lane in 0..2 {
                    let record = &mut records[index + lane];
                    results[index + lane] = if bool::from(tags[lane].ct_eq(record.tag)) {
                        crate::ChaCha20Key::new(keys.at(base + index + lane)).xor_simd4(
                            record.nonce,
                            1,
                            record.body,
                        )
                    } else {
                        record.body.fill(0);
                        Err(Error::Authentication)
                    };
                }
                poly_keys.zeroize();
            }
            continue;
        }
        if common.is_none() {
            if let ChaChaKeySet::Shared(key) = keys {
                common = Some(ChaCha20Poly1305Wide::new(key, ChaChaBackend::Simd4));
            }
        }
        for (lane, (record, result)) in records.iter_mut().zip(results).enumerate() {
            *result =
                match &common {
                    Some(cipher) => cipher.open(record.nonce, record.aad, record.body, record.tag),
                    None => ChaCha20Poly1305Wide::new(keys.at(base + lane), ChaChaBackend::Simd4)
                        .open(record.nonce, record.aad, record.body, record.tag),
                };
        }
    }
    if let Some(words) = &mut shared_words {
        words.zeroize();
    }
    Ok(())
}

#[cfg(test)]
mod tests;
