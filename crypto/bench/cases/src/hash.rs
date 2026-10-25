//! Setup and independent output checking are outside the timed algorithm call.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_hash as h;
use std::hint::black_box;
mod user_key;

const CONTEXT: &str = "newstack crypto benchmark 2026-10-25 key derivation";
#[derive(Clone, Copy)]
enum Kind {
    Sha256,
    Sha256Reference,
    Sha256Stream,
    Compress256,
    Compress256Reference,
    Sha512,
    Sha512Reference,
    Compress512,
    Compress512Reference,
    Blake3,
    Blake3Portable,
    Blake3Keyed,
    Blake3KeyedPortable,
    Blake3KeyedPrepared,
    Blake3Derive,
    Blake3DerivePortable,
    Blake2s,
    Blake2sKeyed,
    Blake2sPrepared,
    Hmac256,
    Hmac256Reference,
    Hmac256Prepared,
    Hmac256Verify,
    Hmac256SameKeyFresh,
    Hmac256SameKeyBulk,
    Hmac512,
    Hmac512Reference,
    Hmac512Prepared,
    Hmac512SameKeyFresh,
    Hmac512SameKeyBulk,
    HkdfExtract,
    HkdfExtractNoSalt,
    HkdfExtractNoSaltReference,
    HkdfFull,
    HkdfFullBulkSalt,
    HkdfExpand,
    HkdfExpandPrepared,
    HkdfExpandSamePrkFresh,
    HkdfExpandSamePrkBulk,
}
enum Prepared {
    None,
    Hmac256(Box<h::PreparedHmacSha256>),
    Hmac512(Box<h::PreparedHmacSha512>),
    Blake2s(Box<h::Blake2sKey>),
    Blake3(Box<h::blake3::Hasher>),
    Hkdf(Box<h::HkdfSha256>),
}
// A raw hash item reserves only pointer/tag metadata, never a native key state.
const _: () = assert!(core::mem::size_of::<Prepared>() <= 2 * core::mem::size_of::<usize>());
struct Item {
    input: Vec<u8>,
    key: [u8; 32],
    tag: [u8; 64],
    output: [u8; 64],
    expected: [u8; 64],
    prepared: Prepared,
}
struct Fixture {
    common_prepared: Option<Prepared>,
    kind: Kind,
    items: Vec<Item>,
    ran: bool,
}

fn fill(seed: u64, size: usize) -> Vec<u8> {
    let mut x = seed;
    (0..size)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}
fn digest32(out: &mut [u8; 64], digest: [u8; 32]) {
    out.fill(0);
    out[..32].copy_from_slice(&digest);
}
fn compress256(input: &[u8], reference: bool) -> [u8; 32] {
    let mut state = h::INITIAL256;
    for block in input.chunks_exact(64) {
        if reference {
            h::baseline::compress256(&mut state, block.try_into().expect("block"));
        } else {
            h::compress256(&mut state, block.try_into().expect("block"));
        }
    }
    let mut out = [0; 32];
    for (word, bytes) in state.iter().zip(out.chunks_mut(4)) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    out
}
fn compress512(input: &[u8], reference: bool) -> [u8; 64] {
    let mut state = h::INITIAL512;
    for block in input.chunks_exact(128) {
        if reference {
            h::baseline::compress512(&mut state, block.try_into().expect("block"));
        } else {
            h::compress512(&mut state, block.try_into().expect("block"));
        }
    }
    let mut out = [0; 64];
    for (word, bytes) in state.iter().zip(out.chunks_mut(8)) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    out
}
fn prepare(params: &Params, kind: Kind) -> Result<Box<dyn Operation>, String> {
    if params.batch == 0
        || params.batch > 500
        || params.message_len > 1024 * 1024
        || params
            .message_len
            .checked_mul(params.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err("hash fixture exceeds bounded size or batch 1..=500".into());
    }
    if matches!(kind, Kind::Compress256 | Kind::Compress256Reference)
        && (params.message_len == 0 || params.message_len % 64 != 0)
    {
        return Err("SHA-256 compression needs a positive multiple of 64 bytes".into());
    }
    if matches!(kind, Kind::Compress512 | Kind::Compress512Reference)
        && (params.message_len == 0 || params.message_len % 128 != 0)
    {
        return Err("SHA-512 compression needs a positive multiple of 128 bytes".into());
    }
    let mut items = Vec::with_capacity(params.batch);
    for i in 0..params.batch {
        let seed = params
            .seed
            .wrapping_add(if params.distinct { i as u64 } else { 0 });
        let input = fill(seed, params.message_len);
        let key_seed = if matches!(
            kind,
            Kind::Hmac256SameKeyFresh
                | Kind::Hmac256SameKeyBulk
                | Kind::Hmac512SameKeyFresh
                | Kind::Hmac512SameKeyBulk
                | Kind::HkdfExpandSamePrkFresh
                | Kind::HkdfExpandSamePrkBulk
        ) {
            params.seed
        } else {
            seed
        };
        let key: [u8; 32] = fill(key_seed ^ 0xa8a6f1932319, 32).try_into().expect("key");
        let mut expected = [0; 64];
        match kind {
            Kind::Sha256 | Kind::Sha256Reference | Kind::Sha256Stream => {
                digest32(&mut expected, h::baseline::sha256(&input))
            }
            Kind::Compress256 | Kind::Compress256Reference => {
                digest32(&mut expected, compress256(&input, true))
            }
            Kind::Sha512 | Kind::Sha512Reference => expected = h::baseline::sha512(&input),
            Kind::Compress512 | Kind::Compress512Reference => expected = compress512(&input, true),
            Kind::Blake3 | Kind::Blake3Portable => {
                digest32(&mut expected, *h::blake3::hash(&input).as_bytes())
            }
            Kind::Blake3Keyed | Kind::Blake3KeyedPortable | Kind::Blake3KeyedPrepared => digest32(
                &mut expected,
                *h::blake3::keyed_hash(&key, &input).as_bytes(),
            ),
            Kind::Blake3Derive | Kind::Blake3DerivePortable => {
                digest32(&mut expected, h::blake3::derive_key(CONTEXT, &input))
            }
            Kind::Blake2s => digest32(&mut expected, h::blake2s(&input)),
            Kind::Blake2sKeyed | Kind::Blake2sPrepared => digest32(
                &mut expected,
                h::blake2s_keyed(&key, &input).map_err(|e| format!("{e:?}"))?,
            ),
            Kind::Hmac256
            | Kind::Hmac256Reference
            | Kind::Hmac256Prepared
            | Kind::Hmac256Verify
            | Kind::Hmac256SameKeyFresh
            | Kind::Hmac256SameKeyBulk => {
                digest32(&mut expected, h::baseline::hmac_sha256(&key, &input))
            }
            Kind::Hmac512
            | Kind::Hmac512Reference
            | Kind::Hmac512Prepared
            | Kind::Hmac512SameKeyFresh
            | Kind::Hmac512SameKeyBulk => expected = h::baseline::hmac_sha512(&key, &input),
            Kind::HkdfExtract => digest32(&mut expected, h::baseline::hmac_sha256(&key, &input)),
            Kind::HkdfExtractNoSalt | Kind::HkdfExtractNoSaltReference => {
                digest32(&mut expected, h::baseline::hmac_sha256(&[0; 32], &input))
            }
            Kind::HkdfFull | Kind::HkdfFullBulkSalt => {
                h::baseline::hkdf_sha256(Some(&[0x31; 32]), &key, &input, &mut expected)
                    .map_err(|e| format!("{e:?}"))?
            }
            Kind::HkdfExpand
            | Kind::HkdfExpandPrepared
            | Kind::HkdfExpandSamePrkFresh
            | Kind::HkdfExpandSamePrkBulk => {
                h::baseline::hkdf_expand_sha256(&key, &input, &mut expected)
                    .map_err(|e| format!("{e:?}"))?
            }
        }
        let mut tag = expected;
        if matches!(kind, Kind::Hmac256Verify) {
            let valid = match params.pattern {
                Pattern::Valid => true,
                Pattern::Invalid => false,
                Pattern::Mixed => i % 2 == 0,
            };
            if !valid {
                tag[if i % 2 == 0 { 0 } else { 31 }] ^= 1;
            }
            expected.fill(0);
            expected[0] = u8::from(valid);
        }
        let prepared = if params.distinct || i == 0 {
            match kind {
                Kind::Hmac256Prepared | Kind::Hmac256Verify => {
                    Prepared::Hmac256(Box::new(h::PreparedHmacSha256::new(&key)))
                }
                Kind::Hmac512Prepared => {
                    Prepared::Hmac512(Box::new(h::PreparedHmacSha512::new(&key)))
                }
                Kind::Blake2sPrepared => Prepared::Blake2s(Box::new(
                    h::Blake2sKey::new(&key).map_err(|e| format!("{e:?}"))?,
                )),
                Kind::Blake3KeyedPrepared => {
                    Prepared::Blake3(Box::new(h::blake3::Hasher::new_keyed(&key)))
                }
                Kind::HkdfExpandPrepared => Prepared::Hkdf(Box::new(h::HkdfSha256::from_prk(&key))),
                _ => Prepared::None,
            }
        } else {
            Prepared::None
        };
        items.push(Item {
            input,
            key,
            tag,
            output: [0; 64],
            expected,
            prepared,
        });
    }
    let common_prepared = if params.distinct {
        None
    } else {
        Some(core::mem::replace(&mut items[0].prepared, Prepared::None))
    };
    Ok(Box::new(Fixture {
        common_prepared,
        kind,
        items,
        ran: false,
    }))
}
impl Fixture {
    // The caller's context is constructed in run, used by every item, and
    // dropped before run returns. Nothing from these contexts survives a call.
    fn run_local_context(&mut self, mut calculate: impl FnMut(&mut Item)) -> u64 {
        let mut checksum = 0u64;
        for item in &mut self.items {
            calculate(item);
            let observed = black_box(item.output);
            checksum = checksum.rotate_left(7)
                ^ u64::from_le_bytes(observed[..8].try_into().expect("checksum"));
        }
        self.ran = true;
        checksum
    }
}
impl Operation for Fixture {
    fn operations_per_run(&self) -> usize {
        self.items.len()
    }

    fn run(&mut self, _iteration: u64) -> u64 {
        match self.kind {
            Kind::Hmac256SameKeyBulk => {
                let key = h::PreparedHmacSha256::new(black_box(&self.items[0].key));
                return self.run_local_context(|item| {
                    digest32(&mut item.output, key.tag(black_box(&item.input)));
                });
            }
            Kind::Hmac512SameKeyBulk => {
                let key = h::PreparedHmacSha512::new(black_box(&self.items[0].key));
                return self.run_local_context(|item| {
                    item.output = key.tag(black_box(&item.input));
                });
            }
            Kind::HkdfFullBulkSalt => {
                let salt = h::PreparedHmacSha256::new(black_box(&[0x31; 32]));
                return self.run_local_context(|item| {
                    h::HkdfSha256::from_prepared_salt(&salt, black_box(&item.key))
                        .expand(black_box(&item.input), &mut item.output)
                        .expect("output bound");
                });
            }
            Kind::HkdfExpandSamePrkBulk => {
                let context = h::HkdfSha256::from_prk(black_box(&self.items[0].key));
                return self.run_local_context(|item| {
                    context
                        .expand(black_box(&item.input), &mut item.output)
                        .expect("output bound");
                });
            }
            _ => {}
        }
        let mut checksum = 0u64;
        for item in &mut self.items {
            let retained = match &mut self.common_prepared {
                Some(context) => context,
                None => &mut item.prepared,
            };
            let input = black_box(item.input.as_slice());
            let key = black_box(&item.key);
            match self.kind {
                Kind::Sha256 => digest32(&mut item.output, h::sha256(input)),
                Kind::Sha256Reference => digest32(&mut item.output, h::baseline::sha256(input)),
                Kind::Sha256Stream => {
                    let mut s = h::Sha256::new();
                    for part in input.chunks(63) {
                        s.update(part).expect("bounded");
                    }
                    digest32(&mut item.output, s.finalize());
                }
                Kind::Compress256 => digest32(&mut item.output, compress256(input, false)),
                Kind::Compress256Reference => digest32(&mut item.output, compress256(input, true)),
                Kind::Sha512 => item.output = h::sha512(input),
                Kind::Sha512Reference => item.output = h::baseline::sha512(input),
                Kind::Compress512 => item.output = compress512(input, false),
                Kind::Compress512Reference => item.output = compress512(input, true),
                Kind::Blake3
                | Kind::Blake3Portable
                | Kind::Blake3Keyed
                | Kind::Blake3KeyedPortable
                | Kind::Blake3Derive
                | Kind::Blake3DerivePortable => {
                    let mut state = match self.kind {
                        Kind::Blake3 => h::blake3::Hasher::new(),
                        Kind::Blake3Portable => h::blake3::Hasher::new_portable(),
                        Kind::Blake3Keyed => h::blake3::Hasher::new_keyed(key),
                        Kind::Blake3KeyedPortable => h::blake3::Hasher::new_keyed_portable(key),
                        Kind::Blake3Derive => h::blake3::Hasher::new_derive_key(CONTEXT),
                        _ => h::blake3::Hasher::new_derive_key_portable(CONTEXT),
                    };
                    state.update(input);
                    digest32(&mut item.output, *state.finalize().as_bytes());
                }
                Kind::Blake3KeyedPrepared => {
                    let Prepared::Blake3(state) = retained else {
                        unreachable!()
                    };
                    state.reset().update(input);
                    digest32(&mut item.output, *state.finalize().as_bytes());
                }
                Kind::Blake2s => digest32(&mut item.output, h::blake2s(input)),
                Kind::Blake2sKeyed => {
                    digest32(&mut item.output, h::blake2s_keyed(key, input).expect("key"))
                }
                Kind::Blake2sPrepared => {
                    let Prepared::Blake2s(key) = &*retained else {
                        unreachable!()
                    };
                    digest32(&mut item.output, key.tag(input));
                }
                Kind::Hmac256 | Kind::Hmac256SameKeyFresh => {
                    digest32(&mut item.output, h::PreparedHmacSha256::new(key).tag(input))
                }
                Kind::Hmac256Reference => {
                    digest32(&mut item.output, h::baseline::hmac_sha256(key, input))
                }
                Kind::Hmac256Prepared => {
                    let Prepared::Hmac256(key) = &*retained else {
                        unreachable!()
                    };
                    digest32(&mut item.output, key.tag(input));
                }
                Kind::Hmac256Verify => {
                    let Prepared::Hmac256(key) = &*retained else {
                        unreachable!()
                    };
                    item.output.fill(0);
                    item.output[0] =
                        u8::from(key.verify(input, item.tag[..32].try_into().expect("tag")));
                }
                Kind::Hmac512 | Kind::Hmac512SameKeyFresh => {
                    item.output = h::PreparedHmacSha512::new(key).tag(input)
                }
                Kind::Hmac512Reference => item.output = h::baseline::hmac_sha512(key, input),
                Kind::Hmac512Prepared => {
                    let Prepared::Hmac512(key) = &*retained else {
                        unreachable!()
                    };
                    item.output = key.tag(input);
                }
                Kind::HkdfExtract => {
                    digest32(&mut item.output, h::HkdfSha256::extract(Some(key), input))
                }
                Kind::HkdfExtractNoSalt => {
                    digest32(&mut item.output, h::HkdfSha256::extract(None, input))
                }
                Kind::HkdfExtractNoSaltReference => {
                    digest32(&mut item.output, h::baseline::hmac_sha256(&[0; 32], input))
                }
                Kind::HkdfFull => h::HkdfSha256::new(Some(&[0x31; 32]), key)
                    .expand(input, &mut item.output)
                    .expect("output bound"),
                Kind::HkdfExpand | Kind::HkdfExpandSamePrkFresh => h::HkdfSha256::from_prk(key)
                    .expand(input, &mut item.output)
                    .expect("output bound"),
                Kind::HkdfExpandPrepared => {
                    let Prepared::Hkdf(context) = &*retained else {
                        unreachable!()
                    };
                    context
                        .expand(input, &mut item.output)
                        .expect("output bound");
                }
                Kind::Hmac256SameKeyBulk
                | Kind::Hmac512SameKeyBulk
                | Kind::HkdfFullBulkSalt
                | Kind::HkdfExpandSamePrkBulk => unreachable!("handled with call-local context"),
            }
            let observed = black_box(item.output);
            checksum = checksum.rotate_left(7)
                ^ u64::from_le_bytes(observed[..8].try_into().expect("checksum"));
        }
        self.ran = true;
        checksum
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("operation has not run".into());
        }
        for (i, item) in self.items.iter().enumerate() {
            if item.output != item.expected {
                return Err(format!("hash output mismatch at item {i}"));
            }
        }
        Ok(())
    }
}

macro_rules! definitions {
    ($(($function:ident, $variant:ident, $id:literal, $description:literal)),* $(,)?) => {
        $(fn $function(p: &Params) -> Result<Box<dyn Operation>, String> { prepare(p, Kind::$variant) })*
        fn variable_message_cases() -> Vec<Case> { vec![$(Case { id: $id, description: $description, prepare: $function }),*] }
    }
}
definitions!(
    (
        s256,
        Sha256,
        "sha256-optimized",
        "SHA-256 optimized rolling schedule and fixed-length paths; fresh context"
    ),
    (
        s256r,
        Sha256Reference,
        "sha256-reference",
        "Pinned RustCrypto SHA-256 complete hash control"
    ),
    (
        s256s,
        Sha256Stream,
        "sha256-stream-63",
        "SHA-256 direct state; complete message in 63-byte updates"
    ),
    (
        c256,
        Compress256,
        "sha256-compress-optimized",
        "Raw SHA-256 compression; positive whole 64-byte blocks, no padding"
    ),
    (
        c256r,
        Compress256Reference,
        "sha256-compress-reference",
        "Pinned RustCrypto raw SHA-256 compression, same whole blocks"
    ),
    (
        s512,
        Sha512,
        "sha512-borrowed",
        "SHA-512 scalar unrolled rolling schedule, borrowed complete-block batches"
    ),
    (
        s512r,
        Sha512Reference,
        "sha512-reference",
        "Pinned RustCrypto SHA-512 complete hash control"
    ),
    (
        c512,
        Compress512,
        "sha512-compress",
        "Raw scalar SHA-512 compression; positive whole 128-byte blocks, no padding"
    ),
    (
        c512r,
        Compress512Reference,
        "sha512-compress-reference",
        "Pinned RustCrypto raw SHA-512 compression, same whole blocks"
    ),
    (
        b3,
        Blake3,
        "blake3-selected",
        "BLAKE3 one-update Hasher; wasm64 SIMD when enabled, same native selection"
    ),
    (
        b3p,
        Blake3Portable,
        "blake3-portable",
        "BLAKE3 one-update Hasher with explicit portable compression backend"
    ),
    (
        b3k,
        Blake3Keyed,
        "blake3-keyed-selected",
        "Keyed BLAKE3 fresh context, selected backend"
    ),
    (
        b3kp,
        Blake3KeyedPortable,
        "blake3-keyed-portable",
        "Keyed BLAKE3 fresh context, explicit portable backend"
    ),
    (
        b3kr,
        Blake3KeyedPrepared,
        "blake3-keyed-reused",
        "Keyed BLAKE3 reset/reuse retained context, selected backend"
    ),
    (
        b3d,
        Blake3Derive,
        "blake3-derive-selected",
        "BLAKE3 standard derive-key, including context hashing, selected backend"
    ),
    (
        b3dp,
        Blake3DerivePortable,
        "blake3-derive-portable",
        "BLAKE3 standard derive-key, including context hashing, portable backend"
    ),
    (
        b2,
        Blake2s,
        "blake2s-hash",
        "RFC 7693 BLAKE2s-256 complete message"
    ),
    (
        b2k,
        Blake2sKeyed,
        "blake2s-keyed-fresh",
        "BLAKE2s-256 keyed MAC including key setup"
    ),
    (
        b2p,
        Blake2sPrepared,
        "blake2s-keyed-prepared",
        "BLAKE2s-256 keyed MAC with retained key context"
    ),
    (
        hm256,
        Hmac256,
        "hmac-sha256-fresh",
        "RFC 4231 HMAC-SHA256 including key preparation"
    ),
    (
        hm256r,
        Hmac256Reference,
        "hmac-sha256-reference",
        "Pinned RustCrypto HMAC-SHA256 including key setup"
    ),
    (
        hm256p,
        Hmac256Prepared,
        "hmac-sha256-prepared",
        "HMAC-SHA256 retained inner/outer chaining values"
    ),
    (
        hm256v,
        Hmac256Verify,
        "hmac-sha256-verify",
        "Prepared HMAC-SHA256 constant-time verification; valid/invalid/mixed tags"
    ),
    (
        hm256sf,
        Hmac256SameKeyFresh,
        "hmac-sha256-bulk-key-fresh",
        "Shared-key HMAC-SHA256 cohort; prepare key for every item inside the call"
    ),
    (
        hm256sb,
        Hmac256SameKeyBulk,
        "hmac-sha256-bulk-key-reused",
        "Shared-key HMAC-SHA256 cohort; prepare key once inside each call"
    ),
    (
        hm512,
        Hmac512,
        "hmac-sha512-fresh",
        "HMAC-SHA512 including key preparation"
    ),
    (
        hm512r,
        Hmac512Reference,
        "hmac-sha512-reference",
        "Pinned RustCrypto HMAC-SHA512 including key setup"
    ),
    (
        hm512p,
        Hmac512Prepared,
        "hmac-sha512-prepared",
        "HMAC-SHA512 retained inner/outer chaining values"
    ),
    (
        hm512sf,
        Hmac512SameKeyFresh,
        "hmac-sha512-bulk-key-fresh",
        "Shared-key HMAC-SHA512 cohort; prepare key for every item inside the call"
    ),
    (
        hm512sb,
        Hmac512SameKeyBulk,
        "hmac-sha512-bulk-key-reused",
        "Shared-key HMAC-SHA512 cohort; prepare key once inside each call"
    ),
    (
        hkx,
        HkdfExtract,
        "hkdf-sha256-extract",
        "RFC 5869 Extract, message is IKM, fixed 32-byte salt"
    ),
    (
        hkxn,
        HkdfExtractNoSalt,
        "hkdf-sha256-extract-no-salt",
        "RFC 5869 Extract with omitted salt; compile-time zero-salt HMAC prefixes"
    ),
    (
        hkxnr,
        HkdfExtractNoSaltReference,
        "hkdf-sha256-extract-no-salt-reference",
        "RFC 5869 omitted-salt Extract, pinned RustCrypto HMAC with key setup"
    ),
    (
        hkf,
        HkdfFull,
        "hkdf-sha256-full",
        "RFC 5869 Extract plus 64-byte Expand; message is info"
    ),
    (
        hkfs,
        HkdfFullBulkSalt,
        "hkdf-sha256-full-bulk-salt",
        "RFC 5869 Extract plus 64-byte Expand; salt prepared once inside each call"
    ),
    (
        hke,
        HkdfExpand,
        "hkdf-sha256-expand-fresh",
        "HKDF 64-byte Expand including PRK preparation; message is info"
    ),
    (
        hkep,
        HkdfExpandPrepared,
        "hkdf-sha256-expand-prepared",
        "HKDF 64-byte Expand with retained prepared PRK; message is info"
    ),
    (
        hkesf,
        HkdfExpandSamePrkFresh,
        "hkdf-sha256-expand-bulk-prk-fresh",
        "Shared-PRK HKDF 64-byte Expand; prepare PRK for each item inside the call"
    ),
    (
        hkesb,
        HkdfExpandSamePrkBulk,
        "hkdf-sha256-expand-bulk-prk-reused",
        "Shared-PRK HKDF 64-byte Expand; prepare PRK once inside each call"
    ),
);

pub fn cases() -> Vec<Case> {
    let mut cases = variable_message_cases();
    cases.extend(user_key::cases());
    cases
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_cases_check_repeated_and_distinct() {
        for case in variable_message_cases() {
            for distinct in [false, true] {
                for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                    let mut fixture = (case.prepare)(&Params {
                        message_len: 128,
                        batch: 3,
                        seed: 17,
                        pattern,
                        distinct,
                    })
                    .unwrap();
                    fixture.run(0);
                    fixture.check().unwrap();
                    fixture.run(1);
                    fixture.check().unwrap();
                }
            }
        }
    }

    #[test]
    fn driver_counts_each_hash_cohort_once_through_batch500() {
        for count in [1, 8, 32, 100, 128, 500] {
            for case in variable_message_cases() {
                let mut fixture = (case.prepare)(&Params {
                    message_len: 128,
                    batch: count,
                    seed: 37,
                    pattern: Pattern::Mixed,
                    distinct: false,
                })
                .unwrap();
                let group = fixture.operations_per_run();
                assert_eq!(group, count, "{} must consume the whole cohort", case.id);
                assert_eq!(count / group, 1, "{} must run once per cohort", case.id);
                for round in 0..2 {
                    for i in 0..count / group {
                        fixture.run((round + i) as u64);
                    }
                    fixture
                        .check()
                        .unwrap_or_else(|e| panic!("{} batch{count}: {e}", case.id));
                }
            }
        }
    }

    #[test]
    fn call_local_context_pairs_do_all100_independent_outputs() {
        let registered = cases();
        for (fresh, reused) in [
            ("hmac-sha256-bulk-key-fresh", "hmac-sha256-bulk-key-reused"),
            ("hmac-sha512-bulk-key-fresh", "hmac-sha512-bulk-key-reused"),
            ("hkdf-sha256-full", "hkdf-sha256-full-bulk-salt"),
            (
                "hkdf-sha256-expand-bulk-prk-fresh",
                "hkdf-sha256-expand-bulk-prk-reused",
            ),
            (
                "hkdf-sha256-extract-no-salt-reference",
                "hkdf-sha256-extract-no-salt",
            ),
        ] {
            for message_len in [32, 128, 512, 2048] {
                for distinct in [false, true] {
                    let params = Params {
                        message_len,
                        batch: 100,
                        seed: 0x87383,
                        pattern: Pattern::Valid,
                        distinct,
                    };
                    let mut a =
                        (registered.iter().find(|c| c.id == fresh).unwrap().prepare)(&params)
                            .unwrap();
                    let mut b =
                        (registered.iter().find(|c| c.id == reused).unwrap().prepare)(&params)
                            .unwrap();
                    assert_eq!(a.operations_per_run(), 100);
                    assert_eq!(b.operations_per_run(), 100);
                    for call in 0..2 {
                        assert_eq!(a.run(call), b.run(call), "{fresh}/{reused} {message_len}");
                        a.check().unwrap();
                        b.check().unwrap();
                    }
                }
            }
        }
    }
}
