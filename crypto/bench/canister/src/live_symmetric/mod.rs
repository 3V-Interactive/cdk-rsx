//! Complete call-local authenticated open over real incoming ciphertexts.
//! No setup, secret cache, application state or retained runtime memory.
pub mod api;
use crate::driver::instructions;
use api::*;
use cdk_rsx::wire::bytes::ByteBuf;
use cdk_rsx_crypto_symmetric as s;
use std::hint::black_box;
use zeroize::Zeroize;

// Both reference and candidate enum allocations remain on the stack. Context
// constructors/destructors are inside the measured body, once per actual key.
enum Cipher {
    ChaCha(s::ChaCha20Poly1305),
    XChaCha(s::XChaCha20Poly1305),
    G128(s::Aes128Gcm),
    G256(s::Aes256Gcm),
    S128(s::Aes128GcmSiv),
    S256(s::Aes256GcmSiv),
    Ascon(s::AsconAead128),
    ChaChaFast(s::ChaCha20Poly1305Wide),
    XChaChaFast(s::XChaCha20Poly1305Wide),
    G128Fast(s::Aes128GcmPrepared64),
    G256Fast(s::Aes256GcmPrepared64),
    S128Fast(s::Aes128GcmSivBatched),
    S256Fast(s::Aes256GcmSivBatched),
}
impl Cipher {
    fn new(config: OpenConfig, key: &[u8]) -> Self {
        match (config.algorithm, config.backend) {
            (0, 0) => Self::ChaCha(s::ChaCha20Poly1305::new(key.try_into().unwrap())),
            (1, 0) => Self::XChaCha(s::XChaCha20Poly1305::new(key.try_into().unwrap())),
            (2, 0) => Self::G128(s::Aes128Gcm::new(key.try_into().unwrap())),
            (3, 0) => Self::G256(s::Aes256Gcm::new(key.try_into().unwrap())),
            (4, 0) => Self::S128(s::Aes128GcmSiv::new(key.try_into().unwrap())),
            (5, 0) => Self::S256(s::Aes256GcmSiv::new(key.try_into().unwrap())),
            (6, _) => Self::Ascon(s::AsconAead128::new(key.try_into().unwrap())),
            (0, 1) => Self::ChaChaFast(s::ChaCha20Poly1305Wide::new(
                key.try_into().unwrap(),
                s::ChaChaBackend::Simd4,
            )),
            (1, 1) => Self::XChaChaFast(s::XChaCha20Poly1305Wide::new(
                key.try_into().unwrap(),
                s::ChaChaBackend::Simd4,
            )),
            (2, 1) => Self::G128Fast(s::Aes128GcmPrepared64::new(key.try_into().unwrap())),
            (3, 1) => Self::G256Fast(s::Aes256GcmPrepared64::new(key.try_into().unwrap())),
            (4, 1) => Self::S128Fast(s::Aes128GcmSivBatched::new(key.try_into().unwrap())),
            (5, 1) => Self::S256Fast(s::Aes256GcmSivBatched::new(key.try_into().unwrap())),
            _ => unreachable!("validated algorithm/backend"),
        }
    }
    fn open(
        &self,
        nonce: &[u8],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
        fast: bool,
    ) -> Result<(), s::Error> {
        macro_rules! open {
            ($c:expr) => {
                $c.open(nonce.try_into().unwrap(), aad, body, tag)
            };
        }
        match self {
            Self::ChaCha(c) => open!(c),
            Self::XChaCha(c) => open!(c),
            Self::G128(c) => open!(c),
            Self::G256(c) => open!(c),
            Self::S128(c) => open!(c),
            Self::S256(c) => open!(c),
            Self::ChaChaFast(c) => open!(c),
            Self::XChaChaFast(c) => open!(c),
            Self::G128Fast(c) => open!(c),
            Self::G256Fast(c) => open!(c),
            Self::S128Fast(c) => open!(c),
            Self::S256Fast(c) => open!(c),
            Self::Ascon(c) => {
                if fast {
                    c.open_unrolled(nonce.try_into().unwrap(), aad, body, tag)
                } else {
                    open!(c)
                }
            }
        }
    }
}
fn widths(algorithm: u8) -> Option<(usize, usize)> {
    match algorithm {
        0 => Some((32, 12)),
        1 => Some((32, 24)),
        2 | 4 => Some((16, 12)),
        3 | 5 => Some((32, 12)),
        6 => Some((16, 16)),
        _ => None,
    }
}
fn config_check(config: OpenConfig) -> Result<(usize, usize), String> {
    let widths = widths(config.algorithm).ok_or("algorithm must be0..6")?;
    if config.backend > 3 || config.buffer_mode > 2 {
        return Err("backend must be0..3 and buffer_mode0..2".into());
    }
    if config.backend >= 2 && (config.algorithm != 0 || config.buffer_mode != 0) {
        return Err("cohort backends require ChaCha20-Poly1305 and in-place buffers".into());
    }
    Ok(widths)
}
fn keys_check(keys: &[u8], count: usize, key_len: usize) -> Result<usize, String> {
    if count == 0 || count > MAX_RECORDS {
        return Err("open requires1..500 records".into());
    }
    if keys.len() == key_len {
        Ok(1)
    } else if keys.len() == count * key_len {
        Ok(count)
    } else {
        Err("keys must contain exactly one key or one key per record".into())
    }
}
fn checked_sum(lengths: &[u32]) -> Option<usize> {
    lengths
        .iter()
        .try_fold(0usize, |sum, &n| sum.checked_add(n as usize))
}
fn process(
    cipher: Option<&Cipher>,
    config: OpenConfig,
    nonce: &[u8],
    aad: &[u8],
    body: &mut [u8],
    tag: &[u8],
    scratch: &mut Vec<u8>,
    stats: &mut OpenStats,
) -> bool {
    if config.control {
        black_box(nonce);
        black_box(aad);
        black_box(tag);
        black_box(&*body);
        body.zeroize();
        return false;
    }
    let cipher = cipher.expect("non-control context");
    let tag = black_box(tag.try_into().expect("validated tag"));
    let open = |body: &mut [u8]| {
        cipher
            .open(
                black_box(nonce),
                black_box(aad),
                body,
                tag,
                config.backend == 1,
            )
            .is_ok()
    };
    let result = match config.buffer_mode {
        0 => open(body),
        1 => {
            let mut copy = black_box(&*body).to_vec();
            if !copy.is_empty() {
                stats.scratch_allocations += 1;
            }
            stats.scratch_bytes += copy.len() as u64;
            let result = open(&mut copy);
            body.copy_from_slice(black_box(&copy));
            stats.copied_body_bytes += 2 * body.len() as u64;
            copy.zeroize();
            drop(copy);
            result
        }
        2 => {
            scratch[..body.len()].copy_from_slice(black_box(&*body));
            let result = open(&mut scratch[..body.len()]);
            body.copy_from_slice(black_box(&scratch[..body.len()]));
            stats.copied_body_bytes += 2 * body.len() as u64;
            result
        }
        _ => unreachable!(),
    };
    black_box(&*body);
    black_box(result);
    result
}
fn scratch(config: OpenConfig, max_body: usize, stats: &mut OpenStats) -> Vec<u8> {
    if config.buffer_mode == 2 && !config.control && max_body > 0 {
        stats.scratch_allocations = 1;
        stats.scratch_bytes = max_body as u64;
        vec![0; max_body]
    } else {
        Vec::new()
    }
}

fn cohort(
    keys: &[u8],
    records: &mut Vec<s::ChaChaOpenRecord<'_>>,
    config: OpenConfig,
    stats: &mut OpenStats,
) -> Vec<Result<(), s::Error>> {
    let (keys, remainder) = keys.as_chunks::<32>();
    assert!(remainder.is_empty());
    let key_set = if keys.len() == 1 {
        s::ChaChaKeySet::Shared(&keys[0])
    } else {
        s::ChaChaKeySet::Distinct(keys)
    };
    let mut results = vec![Err(s::Error::Authentication); records.len()];
    stats.cohort_calls = 1;
    stats.cohort_key_inputs = keys.len() as u16;
    stats.cohort_workspace_allocations = 2;
    stats.cohort_workspace_bytes =
        (records.capacity() * core::mem::size_of::<s::ChaChaOpenRecord<'_>>()
            + results.capacity() * core::mem::size_of::<Result<(), s::Error>>()) as u64;
    stats.cohort_uniform_groups = records
        .chunks(4)
        .filter(|group| {
            group.len() == 4
                && group.iter().all(|r| {
                    r.body.len() == group[0].body.len() && r.aad.len() == group[0].aad.len()
                })
        })
        .count() as u16;
    let backend = if config.backend == 2 {
        s::ChaChaCohortBackend::Simd4
    } else {
        s::ChaChaCohortBackend::Simd4Poly2
    };
    s::chachapoly_open_cohort(
        black_box(key_set),
        black_box(records),
        black_box(&mut results),
        backend,
    )
    .expect("all cohort counts and lengths admitted before mutation");
    results
}

pub(crate) fn open_records(mut request: RecordRequest) -> RecordReport {
    let config = request.config;
    let mut stats = OpenStats::new(config);
    let admission = (|| {
        let (key_len, nonce_len) = config_check(config)?;
        let count = request.records.len();
        let keys = keys_check(&request.keys, count, key_len)?;
        let mut bytes = request.keys.len();
        for row in &request.records {
            if row.nonce.len() != nonce_len || row.tag.len() != 16 {
                return Err("wrong nonce/tag length".into());
            }
            bytes = bytes
                .checked_add(row.body.len())
                .and_then(|n| n.checked_add(row.aad.len() + nonce_len + 16))
                .ok_or("input size overflow")?;
        }
        if bytes > MAX_WIRE_BYTES {
            return Err("aggregate input exceeds2MiB".into());
        }
        Ok((key_len, keys))
    })();
    let (key_len, key_count) = match admission {
        Ok(v) => v,
        Err(error) => {
            stats.error = error;
            request.keys.as_mut_slice().zeroize();
            for row in &mut request.records {
                row.body.as_mut_slice().zeroize();
            }
            return RecordReport {
                stats,
                outputs: Vec::new(),
            };
        }
    };
    let start = instructions();
    let count = request.records.len();
    stats.logical_operations = count as u16;
    stats.ciphertext_bytes = request.records.iter().map(|r| r.body.len() as u64).sum();
    stats.aad_bytes = request.records.iter().map(|r| r.aad.len() as u64).sum();
    let mut scratch = scratch(
        config,
        request.records.iter().map(|r| r.body.len()).max().unwrap(),
        &mut stats,
    );
    let shared = if key_count == 1 && !config.control && config.backend < 2 {
        Some(Cipher::new(config, black_box(&request.keys)))
    } else {
        None
    };
    let mut outputs = Vec::with_capacity(count);
    if config.backend >= 2 && !config.control {
        let mut borrowed: Vec<_> = request
            .records
            .iter_mut()
            .map(|r| s::ChaChaOpenRecord {
                nonce: r.nonce.as_slice().try_into().unwrap(),
                aad: &r.aad,
                body: r.body.as_mut_slice(),
                tag: r.tag.as_slice().try_into().unwrap(),
            })
            .collect();
        let results = cohort(&request.keys, &mut borrowed, config, &mut stats);
        drop(borrowed);
        for (row, result) in request.records.into_iter().zip(results.iter()) {
            black_box(&row.body);
            outputs.push(OpenOutput {
                authenticated: result.is_ok(),
                body: row.body,
            });
        }
        drop(results);
    } else {
        for (index, mut row) in request.records.into_iter().enumerate() {
            let temporary;
            let cipher = if config.control {
                None
            } else if let Some(cipher) = shared.as_ref() {
                Some(cipher)
            } else {
                temporary = Cipher::new(
                    config,
                    black_box(&request.keys[index * key_len..(index + 1) * key_len]),
                );
                Some(&temporary)
            };
            let authenticated = process(
                cipher,
                config,
                &row.nonce,
                &row.aad,
                row.body.as_mut_slice(),
                &row.tag,
                &mut scratch,
                &mut stats,
            );
            outputs.push(OpenOutput {
                authenticated,
                body: row.body,
            });
            // Nonce/AAD/tag buffers and each fresh context drop before the ending probe.
        }
    }
    drop(shared);
    scratch.zeroize();
    drop(scratch);
    request.keys.as_mut_slice().zeroize();
    drop(request.keys);
    if !config.control {
        if config.backend < 2 {
            stats.key_contexts_built = key_count as u16;
            stats.key_contexts_dropped = key_count as u16;
        }
        stats.within_call_key_reuses = (count - key_count) as u16;
    }
    stats.body_instructions = instructions() - start;
    stats.ok = true;
    RecordReport { stats, outputs }
}

pub(crate) fn open_packed(mut request: PackedRequest) -> PackedReport {
    let config = request.config;
    let mut stats = OpenStats::new(config);
    let admission = (|| {
        let (key_len, nonce_len) = config_check(config)?;
        let count = request.body_lengths.len();
        let keys = keys_check(&request.keys, count, key_len)?;
        if request.aad_lengths.len() != count
            || request.nonces.len() != count * nonce_len
            || request.tags.len() != count * 16
            || checked_sum(&request.body_lengths) != Some(request.bodies.len())
            || checked_sum(&request.aad_lengths) != Some(request.aad.len())
        {
            return Err("packed lengths do not exactly cover their arenas".into());
        }
        let bytes = [
            request.keys.len(),
            request.nonces.len(),
            request.tags.len(),
            request.aad.len(),
            request.bodies.len(),
        ]
        .into_iter()
        .try_fold(0usize, |sum, n| sum.checked_add(n))
        .ok_or("input size overflow")?;
        if bytes > MAX_WIRE_BYTES {
            return Err("aggregate input exceeds2MiB".into());
        }
        Ok((key_len, nonce_len, keys))
    })();
    let (key_len, nonce_len, key_count) = match admission {
        Ok(v) => v,
        Err(error) => {
            stats.error = error;
            request.keys.as_mut_slice().zeroize();
            request.bodies.as_mut_slice().zeroize();
            return PackedReport {
                stats,
                authenticated: ByteBuf::new(),
                body_lengths: Vec::new(),
                plaintext: ByteBuf::new(),
            };
        }
    };
    let start = instructions();
    let count = request.body_lengths.len();
    stats.logical_operations = count as u16;
    stats.ciphertext_bytes = request.bodies.len() as u64;
    stats.aad_bytes = request.aad.len() as u64;
    let mut scratch = scratch(
        config,
        request.body_lengths.iter().copied().max().unwrap() as usize,
        &mut stats,
    );
    let shared = if key_count == 1 && !config.control && config.backend < 2 {
        Some(Cipher::new(config, black_box(&request.keys)))
    } else {
        None
    };
    let mut authenticated = vec![0u8; count];
    if config.backend >= 2 && !config.control {
        let mut borrowed = Vec::with_capacity(count);
        let mut bodies = request.bodies.as_mut_slice();
        let mut aad_offset = 0;
        for index in 0..count {
            let (body, rest) =
                core::mem::take(&mut bodies).split_at_mut(request.body_lengths[index] as usize);
            bodies = rest;
            let aad_len = request.aad_lengths[index] as usize;
            borrowed.push(s::ChaChaOpenRecord {
                nonce: request.nonces[index * 12..(index + 1) * 12]
                    .try_into()
                    .unwrap(),
                aad: &request.aad[aad_offset..aad_offset + aad_len],
                body,
                tag: request.tags[index * 16..(index + 1) * 16]
                    .try_into()
                    .unwrap(),
            });
            aad_offset += aad_len;
        }
        let results = cohort(&request.keys, &mut borrowed, config, &mut stats);
        drop(borrowed);
        for (out, result) in authenticated.iter_mut().zip(&results) {
            *out = result.is_ok() as u8;
        }
        black_box(&request.bodies);
        drop(results);
    } else {
        let mut body_offset = 0;
        let mut aad_offset = 0;
        for index in 0..count {
            let temporary;
            let cipher = if config.control {
                None
            } else if let Some(cipher) = shared.as_ref() {
                Some(cipher)
            } else {
                temporary = Cipher::new(
                    config,
                    black_box(&request.keys[index * key_len..(index + 1) * key_len]),
                );
                Some(&temporary)
            };
            let body_len = request.body_lengths[index] as usize;
            let aad_len = request.aad_lengths[index] as usize;
            authenticated[index] = process(
                cipher,
                config,
                &request.nonces[index * nonce_len..(index + 1) * nonce_len],
                &request.aad[aad_offset..aad_offset + aad_len],
                &mut request.bodies[body_offset..body_offset + body_len],
                &request.tags[index * 16..(index + 1) * 16],
                &mut scratch,
                &mut stats,
            ) as u8;
            body_offset += body_len;
            aad_offset += aad_len;
        }
    }
    drop(shared);
    scratch.zeroize();
    drop(scratch);
    request.keys.as_mut_slice().zeroize();
    drop(request.keys);
    drop(request.nonces);
    drop(request.tags);
    drop(request.aad);
    drop(request.aad_lengths);
    if !config.control {
        if config.backend < 2 {
            stats.key_contexts_built = key_count as u16;
            stats.key_contexts_dropped = key_count as u16;
        }
        stats.within_call_key_reuses = (count - key_count) as u16;
    }
    stats.body_instructions = instructions() - start;
    stats.ok = true;
    PackedReport {
        stats,
        authenticated: ByteBuf::from(authenticated),
        body_lengths: request.body_lengths,
        plaintext: request.bodies,
    }
}

#[cfg(test)]
mod tests;
