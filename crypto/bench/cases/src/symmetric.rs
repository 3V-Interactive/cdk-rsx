//! All buffers are allocated at setup. Timed in-place cases include restoring
//! the caller buffer; the copy control makes that work explicit.
//! Existing AEAD cases replay fixed key/nonce/AAD/plaintext fixtures across
//! calls. The `*-records` seal cases instead use one key with record-specific
//! input/AAD and nonce counters that advance across the driver's cohorts.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_symmetric as s;
use std::hint::black_box;

#[path = "symmetric_chacha.rs"]
mod chacha_candidates;
// The root build owner chooses candidate registration for matched IC runs.
pub(crate) use chacha_candidates::cases as chacha_candidate_cases;
#[path = "symmetric_cohort.rs"]
mod chacha_cohort;
pub(crate) use chacha_cohort::cases as chacha_cohort_cases;

#[derive(Clone, Copy)]
enum Algorithm {
    ChaCha,
    XChaCha,
    Gcm128,
    Gcm256,
    Siv128,
    Siv256,
    Ascon,
    AsconUnrolled,
}
#[derive(Clone, Copy)]
enum Kind {
    Copy,
    ChaChaBlock,
    ChaChaFresh,
    ChaChaPrepared,
    ChaChaReference,
    HChaCha,
    PolyFresh,
    PolyPrepared,
    PolyVerify,
    Aes128Fresh,
    Aes128Prepared,
    Aes256Fresh,
    Aes256Prepared,
    GHash,
    Polyval,
    AsconHash,
    AsconXof,
    AsconCxof,
    Seal(Algorithm, bool),
    Open(Algorithm, bool),
}
enum Cipher {
    ChaCha(s::ChaCha20Poly1305),
    XChaCha(s::XChaCha20Poly1305),
    Gcm128(s::Aes128Gcm),
    Gcm256(s::Aes256Gcm),
    Siv128(s::Aes128GcmSiv),
    Siv256(s::Aes256GcmSiv),
    Ascon(s::AsconAead128, bool),
}
impl Cipher {
    fn new(algorithm: Algorithm, key: &[u8; 32]) -> Self {
        match algorithm {
            Algorithm::ChaCha => Self::ChaCha(s::ChaCha20Poly1305::new(key)),
            Algorithm::XChaCha => Self::XChaCha(s::XChaCha20Poly1305::new(key)),
            Algorithm::Gcm128 => {
                Self::Gcm128(s::Aes128Gcm::new(key[..16].try_into().expect("key")))
            }
            Algorithm::Gcm256 => Self::Gcm256(s::Aes256Gcm::new(key)),
            Algorithm::Siv128 => {
                Self::Siv128(s::Aes128GcmSiv::new(key[..16].try_into().expect("key")))
            }
            Algorithm::Siv256 => Self::Siv256(s::Aes256GcmSiv::new(key)),
            Algorithm::Ascon | Algorithm::AsconUnrolled => Self::Ascon(
                s::AsconAead128::new(key[..16].try_into().expect("key")),
                matches!(algorithm, Algorithm::AsconUnrolled),
            ),
        }
    }
    fn seal(&self, nonce: &[u8; 24], aad: &[u8], body: &mut [u8]) -> Result<[u8; 16], s::Error> {
        match self {
            Self::ChaCha(c) => c.seal(nonce[..12].try_into().expect("nonce"), aad, body),
            Self::XChaCha(c) => c.seal(nonce, aad, body),
            Self::Gcm128(c) => c.seal(nonce[..12].try_into().expect("nonce"), aad, body),
            Self::Gcm256(c) => c.seal(nonce[..12].try_into().expect("nonce"), aad, body),
            Self::Siv128(c) => c.seal(nonce[..12].try_into().expect("nonce"), aad, body),
            Self::Siv256(c) => c.seal(nonce[..12].try_into().expect("nonce"), aad, body),
            Self::Ascon(c, false) => c.seal(nonce[..16].try_into().expect("nonce"), aad, body),
            Self::Ascon(c, true) => {
                c.seal_unrolled(nonce[..16].try_into().expect("nonce"), aad, body)
            }
        }
    }
    fn open(
        &self,
        nonce: &[u8; 24],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), s::Error> {
        match self {
            Self::ChaCha(c) => c.open(nonce[..12].try_into().expect("nonce"), aad, body, tag),
            Self::XChaCha(c) => c.open(nonce, aad, body, tag),
            Self::Gcm128(c) => c.open(nonce[..12].try_into().expect("nonce"), aad, body, tag),
            Self::Gcm256(c) => c.open(nonce[..12].try_into().expect("nonce"), aad, body, tag),
            Self::Siv128(c) => c.open(nonce[..12].try_into().expect("nonce"), aad, body, tag),
            Self::Siv256(c) => c.open(nonce[..12].try_into().expect("nonce"), aad, body, tag),
            Self::Ascon(c, false) => c.open(nonce[..16].try_into().expect("nonce"), aad, body, tag),
            Self::Ascon(c, true) => {
                c.open_unrolled(nonce[..16].try_into().expect("nonce"), aad, body, tag)
            }
        }
    }
}
enum Prepared {
    None,
    Cipher(Box<Cipher>),
    ChaCha(s::ChaCha20Key),
    Poly(s::Poly1305Key),
    Aes128(Box<s::Aes128Key>),
    Aes256(Box<s::Aes256Key>),
}
struct Item {
    key: [u8; 32],
    nonce: [u8; 24],
    aad: [u8; 32],
    plain: Vec<u8>,
    ciphertext: Vec<u8>,
    body: Vec<u8>,
    blocks: Vec<[u8; 16]>,
    expected: Vec<u8>,
    tag: [u8; 16],
    expected_tag: [u8; 16],
    output: [u8; 64],
    expected_output: [u8; 64],
    success: bool,
    expected_success: bool,
    prepared: Prepared,
}
struct Fixture {
    common_prepared: Option<Prepared>,
    kind: Kind,
    items: Vec<Item>,
    vary_records: bool,
    ran: bool,
}
fn pattern(seed: u64, n: usize) -> Vec<u8> {
    let mut x = seed;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}

fn prepare(p: &Params, kind: Kind) -> Result<Box<dyn Operation>, String> {
    prepare_mode(p, kind, false)
}

fn prepare_records(p: &Params, algorithm: Algorithm) -> Result<Box<dyn Operation>, String> {
    if p.distinct {
        return Err(
            "fixed-key record cases require distinct=false; inputs and nonces vary by record"
                .into(),
        );
    }
    prepare_mode(p, Kind::Seal(algorithm, true), true)
}

fn record_counter(iteration: u64, count: usize, index: usize) -> [u8; 12] {
    // With count <= 500, the largest u64 cohort number needs at most 73 bits.
    let value = iteration as u128 * count as u128 + index as u128;
    value.to_be_bytes()[4..].try_into().expect("96-bit counter")
}

fn prepare_mode(p: &Params, kind: Kind, vary_records: bool) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0
        || p.batch > 500
        || p.message_len > 1024 * 1024
        || p.message_len
            .checked_mul(p.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err("symmetric fixture exceeds bounded bytes or batch 1..=500".into());
    }
    if matches!(
        kind,
        Kind::Aes128Fresh
            | Kind::Aes128Prepared
            | Kind::Aes256Fresh
            | Kind::Aes256Prepared
            | Kind::GHash
            | Kind::Polyval
    ) && (p.message_len == 0 || p.message_len % 16 != 0)
    {
        return Err(
            "raw AES/universal-hash case needs a positive whole 16-byte block length".into(),
        );
    }
    if matches!(kind, Kind::ChaChaBlock) && (p.message_len == 0 || p.message_len % 64 != 0) {
        return Err("ChaCha block case needs a positive whole 64-byte block length".into());
    }
    let mut items = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let seed = p.seed.wrapping_add(if p.distinct { i as u64 } else { 0 });
        let key: [u8; 32] = pattern(seed ^ 0x834df3871, 32).try_into().expect("key");
        let record_seed = if vary_records {
            seed.wrapping_add(i as u64 + 1)
        } else {
            seed
        };
        let mut nonce: [u8; 24] = pattern(record_seed ^ 0xf138daf27, 24)
            .try_into()
            .expect("nonce");
        if vary_records {
            nonce[..12].copy_from_slice(&record_counter(0, p.batch, i));
        }
        let aad: [u8; 32] = pattern(record_seed ^ 0xc9a781e, 32)
            .try_into()
            .expect("aad");
        let mut plain = pattern(record_seed, p.message_len);
        if matches!(kind, Kind::ChaChaBlock) {
            plain.fill(0);
        }
        let mut ciphertext = plain.clone();
        let mut expected = plain.clone();
        let mut expected_output = [0; 64];
        let mut expected_tag = [0; 16];
        let valid = match p.pattern {
            Pattern::Valid => true,
            Pattern::Invalid => false,
            Pattern::Mixed => i % 2 == 0,
        };
        let mut expected_success = true;
        let mut blocks: Vec<[u8; 16]> = plain
            .chunks_exact(16)
            .map(|b| b.try_into().expect("block"))
            .collect();
        match kind {
            Kind::Copy => {}
            Kind::ChaChaBlock
            | Kind::ChaChaFresh
            | Kind::ChaChaPrepared
            | Kind::ChaChaReference => {
                s::chacha20_xor_reference(
                    &key,
                    nonce[..12].try_into().expect("nonce"),
                    1,
                    &mut expected,
                )
                .map_err(|e| format!("{e:?}"))?;
            }
            Kind::HChaCha => expected_output[..32]
                .copy_from_slice(&s::hchacha20(&key, nonce[..16].try_into().expect("nonce"))),
            Kind::PolyFresh | Kind::PolyPrepared | Kind::PolyVerify => {
                expected_tag = s::poly1305_tag(&key, &plain);
                if matches!(kind, Kind::PolyVerify) {
                    expected_success = valid;
                }
            }
            Kind::Aes128Fresh | Kind::Aes128Prepared => {
                let k = s::Aes128Key::new(key[..16].try_into().expect("key"));
                for b in expected.chunks_exact_mut(16) {
                    k.encrypt(b.try_into().expect("block"));
                }
            }
            Kind::Aes256Fresh | Kind::Aes256Prepared => {
                let k = s::Aes256Key::new(&key);
                for b in expected.chunks_exact_mut(16) {
                    k.encrypt(b.try_into().expect("block"));
                }
            }
            Kind::GHash => expected_output[..16]
                .copy_from_slice(&s::ghash(key[..16].try_into().expect("key"), &blocks)),
            Kind::Polyval => expected_output[..16]
                .copy_from_slice(&s::polyval(key[..16].try_into().expect("key"), &blocks)),
            Kind::AsconHash => expected_output[..32].copy_from_slice(&s::ascon::hash256(&plain)),
            Kind::AsconXof => s::ascon::xof128(&plain, &mut expected_output),
            Kind::AsconCxof => s::ascon::cxof128(&aad, &plain, &mut expected_output)
                .map_err(|e| format!("{e:?}"))?,
            Kind::Seal(a, _) | Kind::Open(a, _) => {
                // Loop permutation is the independent control for the unrolled candidate.
                let reference = if matches!(a, Algorithm::AsconUnrolled) {
                    Algorithm::Ascon
                } else {
                    a
                };
                expected_tag = Cipher::new(reference, &key)
                    .seal(&nonce, &aad, &mut ciphertext)
                    .map_err(|e| format!("{e:?}"))?;
                if matches!(kind, Kind::Seal(..)) {
                    expected = ciphertext.clone();
                } else {
                    expected_success = valid;
                    if !valid {
                        expected.fill(0);
                    }
                }
            }
        }
        let mut tag = expected_tag;
        if matches!(kind, Kind::Open(..) | Kind::PolyVerify) && !valid {
            tag[if i % 2 == 0 { 0 } else { 15 }] ^= 1;
        }
        let prepared = if p.distinct || i == 0 {
            match kind {
                Kind::Seal(a, true) | Kind::Open(a, true) => {
                    Prepared::Cipher(Box::new(Cipher::new(a, &key)))
                }
                Kind::ChaChaPrepared => Prepared::ChaCha(s::ChaCha20Key::new(&key)),
                Kind::PolyPrepared | Kind::PolyVerify => Prepared::Poly(s::Poly1305Key::new(&key)),
                Kind::Aes128Prepared => Prepared::Aes128(Box::new(s::Aes128Key::new(
                    key[..16].try_into().expect("key"),
                ))),
                Kind::Aes256Prepared => Prepared::Aes256(Box::new(s::Aes256Key::new(&key))),
                _ => Prepared::None,
            }
        } else {
            Prepared::None
        };
        blocks.shrink_to_fit();
        items.push(Item {
            key,
            nonce,
            aad,
            plain: plain.clone(),
            ciphertext,
            body: plain,
            blocks,
            expected,
            tag,
            expected_tag,
            output: [0; 64],
            expected_output,
            success: false,
            expected_success,
            prepared,
        });
    }
    let common_prepared = if p.distinct {
        None
    } else {
        Some(core::mem::replace(&mut items[0].prepared, Prepared::None))
    };
    Ok(Box::new(Fixture {
        common_prepared,
        kind,
        items,
        vary_records,
        ran: false,
    }))
}
impl Operation for Fixture {
    fn operations_per_run(&self) -> usize {
        self.items.len()
    }

    fn run(&mut self, iteration: u64) -> u64 {
        let mut checksum = 0u64;
        let count = self.items.len();
        for (i, item) in self.items.iter_mut().enumerate() {
            if self.vary_records {
                item.nonce[..12].copy_from_slice(&record_counter(iteration, count, i));
            }
            let retained = match &mut self.common_prepared {
                Some(context) => context,
                None => &mut item.prepared,
            };
            let key = black_box(&item.key);
            let nonce = black_box(&item.nonce);
            let aad = black_box(&item.aad);
            item.success = true;
            match self.kind {
                Kind::Copy => item.body.copy_from_slice(black_box(&item.plain)),
                Kind::ChaChaBlock => {
                    let prepared = s::ChaCha20Key::new(key);
                    for (i, b) in item.body.chunks_exact_mut(64).enumerate() {
                        b.copy_from_slice(
                            &prepared.block(nonce[..12].try_into().expect("nonce"), 1 + i as u32),
                        );
                    }
                }
                Kind::ChaChaFresh => {
                    item.body.copy_from_slice(black_box(&item.plain));
                    s::chacha20_xor(
                        key,
                        nonce[..12].try_into().expect("nonce"),
                        1,
                        &mut item.body,
                    )
                    .expect("bounded");
                }
                Kind::ChaChaReference => {
                    item.body.copy_from_slice(black_box(&item.plain));
                    s::chacha20_xor_reference(
                        key,
                        nonce[..12].try_into().expect("nonce"),
                        1,
                        &mut item.body,
                    )
                    .expect("bounded");
                }
                Kind::ChaChaPrepared => {
                    item.body.copy_from_slice(black_box(&item.plain));
                    let Prepared::ChaCha(k) = &*retained else {
                        unreachable!()
                    };
                    k.xor(nonce[..12].try_into().expect("nonce"), 1, &mut item.body)
                        .expect("bounded");
                }
                Kind::HChaCha => item.output[..32]
                    .copy_from_slice(&s::hchacha20(key, nonce[..16].try_into().expect("nonce"))),
                Kind::PolyFresh => {
                    item.output[..16].copy_from_slice(&s::poly1305_tag(key, black_box(&item.plain)))
                }
                Kind::PolyPrepared => {
                    let Prepared::Poly(k) = &*retained else {
                        unreachable!()
                    };
                    item.output[..16].copy_from_slice(&k.tag(black_box(&item.plain)));
                }
                Kind::PolyVerify => {
                    let Prepared::Poly(k) = &*retained else {
                        unreachable!()
                    };
                    item.success = k.verify(black_box(&item.plain), black_box(&item.tag));
                }
                Kind::Aes128Fresh
                | Kind::Aes128Prepared
                | Kind::Aes256Fresh
                | Kind::Aes256Prepared => {
                    for (b, plain) in item
                        .blocks
                        .iter_mut()
                        .zip(black_box(item.plain.chunks_exact(16)))
                    {
                        b.copy_from_slice(plain);
                    }
                    match self.kind {
                        Kind::Aes128Fresh => s::Aes128Key::new(key[..16].try_into().expect("key"))
                            .encrypt_blocks(&mut item.blocks),
                        Kind::Aes256Fresh => {
                            s::Aes256Key::new(key).encrypt_blocks(&mut item.blocks)
                        }
                        Kind::Aes128Prepared => {
                            let Prepared::Aes128(k) = &*retained else {
                                unreachable!()
                            };
                            k.encrypt_blocks(&mut item.blocks);
                        }
                        _ => {
                            let Prepared::Aes256(k) = &*retained else {
                                unreachable!()
                            };
                            k.encrypt_blocks(&mut item.blocks);
                        }
                    }
                }
                Kind::GHash => item.output[..16].copy_from_slice(&s::ghash(
                    key[..16].try_into().expect("key"),
                    black_box(&item.blocks),
                )),
                Kind::Polyval => item.output[..16].copy_from_slice(&s::polyval(
                    key[..16].try_into().expect("key"),
                    black_box(&item.blocks),
                )),
                Kind::AsconHash => {
                    item.output[..32].copy_from_slice(&s::ascon::hash256(black_box(&item.plain)))
                }
                Kind::AsconXof => s::ascon::xof128(black_box(&item.plain), &mut item.output),
                Kind::AsconCxof => s::ascon::cxof128(aad, black_box(&item.plain), &mut item.output)
                    .expect("customization bound"),
                Kind::Seal(a, prepared) => {
                    item.body.copy_from_slice(black_box(&item.plain));
                    item.output[..16].copy_from_slice(
                        &if prepared {
                            let Prepared::Cipher(c) = &*retained else {
                                unreachable!()
                            };
                            c.seal(nonce, aad, &mut item.body)
                        } else {
                            Cipher::new(a, key).seal(nonce, aad, &mut item.body)
                        }
                        .expect("bounded"),
                    );
                }
                Kind::Open(a, prepared) => {
                    item.body.copy_from_slice(black_box(&item.ciphertext));
                    item.success = if prepared {
                        let Prepared::Cipher(c) = &*retained else {
                            unreachable!()
                        };
                        c.open(nonce, aad, &mut item.body, black_box(&item.tag))
                    } else {
                        Cipher::new(a, key).open(nonce, aad, &mut item.body, black_box(&item.tag))
                    }
                    .is_ok();
                }
            }
            // Observe complete outputs, including failure-wiped bodies and every block.
            black_box(item.body.as_slice());
            black_box(item.blocks.as_slice());
            let output = black_box(item.output);
            black_box(item.success);
            checksum = checksum.rotate_left(7)
                ^ u64::from_le_bytes(output[..8].try_into().expect("checksum"))
                ^ item.success as u64;
            if let Some(byte) = item.body.first() {
                checksum ^= *byte as u64;
            }
            if let Some(block) = item.blocks.first() {
                checksum ^= u64::from_le_bytes(block[..8].try_into().expect("checksum"));
            }
        }
        self.ran = true;
        checksum
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("operation has not run".into());
        }
        for (i, item) in self.items.iter_mut().enumerate() {
            if self.vary_records {
                let Kind::Seal(algorithm, true) = self.kind else {
                    unreachable!()
                };
                let reference = if matches!(algorithm, Algorithm::AsconUnrolled) {
                    Algorithm::Ascon
                } else {
                    algorithm
                };
                item.expected.copy_from_slice(&item.plain);
                item.expected_tag = Cipher::new(reference, &item.key)
                    .seal(&item.nonce, &item.aad, &mut item.expected)
                    .map_err(|e| format!("record reference seal: {e:?}"))?;
            }
            let correct = match self.kind {
                Kind::HChaCha
                | Kind::GHash
                | Kind::Polyval
                | Kind::AsconHash
                | Kind::AsconXof
                | Kind::AsconCxof => item.output == item.expected_output,
                Kind::PolyFresh | Kind::PolyPrepared => item.output[..16] == item.expected_tag,
                Kind::PolyVerify => item.success == item.expected_success,
                Kind::Aes128Fresh
                | Kind::Aes128Prepared
                | Kind::Aes256Fresh
                | Kind::Aes256Prepared => item
                    .blocks
                    .iter()
                    .flatten()
                    .copied()
                    .eq(item.expected.iter().copied()),
                Kind::Seal(..) => {
                    item.body == item.expected && item.output[..16] == item.expected_tag
                }
                Kind::Open(..) => {
                    item.body == item.expected && item.success == item.expected_success
                }
                _ => item.body == item.expected,
            };
            if !correct {
                return Err(format!("symmetric complete output mismatch at item {i}"));
            }
        }
        Ok(())
    }
}
macro_rules! definitions {
    ($(($function:ident,$kind:expr,$id:literal,$description:literal)),*$(,)?)=>{
        $(fn $function(p:&Params)->Result<Box<dyn Operation>,String>{prepare(p,$kind)})*
        pub fn cases()->Vec<Case>{
            let mut cases = vec![$(Case{id:$id,description:$description,prepare:$function}),*];
            cases.extend(record_cases());
            cases
        }
    }
}

fn record_cases() -> Vec<Case> {
    vec![
        Case {
            id: "chachapoly-seal-prepared-records",
            description: "One prepared ChaCha20-Poly1305 key, varying input/AAD and advancing nonce per record",
            prepare: |p| prepare_records(p, Algorithm::ChaCha),
        },
        Case {
            id: "xchachapoly-seal-prepared-records",
            description: "One prepared XChaCha20-Poly1305 key, varying input/AAD and advancing nonce per record",
            prepare: |p| prepare_records(p, Algorithm::XChaCha),
        },
        Case {
            id: "aes128gcm-seal-prepared-records",
            description: "One prepared AES-128-GCM key, varying input/AAD and advancing nonce per record",
            prepare: |p| prepare_records(p, Algorithm::Gcm128),
        },
        Case {
            id: "aes256gcm-seal-prepared-records",
            description: "One prepared AES-256-GCM key, varying input/AAD and advancing nonce per record",
            prepare: |p| prepare_records(p, Algorithm::Gcm256),
        },
        Case {
            id: "aes128gcmsiv-seal-prepared-records",
            description: "One prepared AES-128-GCM-SIV key, varying input/AAD and advancing nonce per record",
            prepare: |p| prepare_records(p, Algorithm::Siv128),
        },
        Case {
            id: "aes256gcmsiv-seal-prepared-records",
            description: "One prepared AES-256-GCM-SIV key, varying input/AAD and advancing nonce per record",
            prepare: |p| prepare_records(p, Algorithm::Siv256),
        },
        Case {
            id: "ascon-seal-prepared-records",
            description: "One prepared final Ascon key, loop permutation, varying records and advancing nonces",
            prepare: |p| prepare_records(p, Algorithm::Ascon),
        },
        Case {
            id: "ascon-seal-unrolled-records",
            description: "Same varying records and advancing nonces with the explicit unrolled Ascon candidate",
            prepare: |p| prepare_records(p, Algorithm::AsconUnrolled),
        },
    ]
}
definitions!(
    (
        copy,
        Kind::Copy,
        "symmetric-buffer-copy",
        "Caller-buffer restore only; matched reset-copy control"
    ),
    (
        chb,
        Kind::ChaChaBlock,
        "chacha20-blocks",
        "RFC 8439 scalar block function, whole 64-byte blocks, includes key-word setup"
    ),
    (
        chf,
        Kind::ChaChaFresh,
        "chacha20-inplace-fresh",
        "Scalar ChaCha20 in-place XOR plus restore, fresh key words"
    ),
    (
        chp,
        Kind::ChaChaPrepared,
        "chacha20-inplace-prepared",
        "Scalar ChaCha20 in-place XOR plus restore, retained key words"
    ),
    (
        chr,
        Kind::ChaChaReference,
        "chacha20-reference",
        "Pinned RustCrypto ChaCha20 XOR plus restore"
    ),
    (
        hch,
        Kind::HChaCha,
        "hchacha20",
        "Established HChaCha20 subkey primitive; fixed 32-byte key and 16-byte nonce"
    ),
    (
        polyf,
        Kind::PolyFresh,
        "poly1305-fresh",
        "RFC 8439 Poly1305 tag including one-time key preparation; public benchmark key"
    ),
    (
        polyp,
        Kind::PolyPrepared,
        "poly1305-prepared",
        "Poly1305 tag with retained context; repeated public test key only"
    ),
    (
        polyv,
        Kind::PolyVerify,
        "poly1305-verify",
        "Poly1305 constant-time verification; valid/invalid/mixed tags"
    ),
    (
        a128f,
        Kind::Aes128Fresh,
        "aes128-blocks-fresh",
        "AES-128 whole-block encryption including schedule and input restore"
    ),
    (
        a128p,
        Kind::Aes128Prepared,
        "aes128-blocks-prepared",
        "AES-128 parallel whole-block encryption with retained schedule plus restore"
    ),
    (
        a256f,
        Kind::Aes256Fresh,
        "aes256-blocks-fresh",
        "AES-256 whole-block encryption including schedule and input restore"
    ),
    (
        a256p,
        Kind::Aes256Prepared,
        "aes256-blocks-prepared",
        "AES-256 parallel whole-block encryption with retained schedule plus restore"
    ),
    (
        gh,
        Kind::GHash,
        "ghash-blocks",
        "Raw GHASH complete 16-byte blocks including key setup, no AEAD framing"
    ),
    (
        pv,
        Kind::Polyval,
        "polyval-blocks",
        "Raw POLYVAL complete 16-byte blocks including key setup, no AEAD framing"
    ),
    (
        ash,
        Kind::AsconHash,
        "ascon-hash256",
        "Final NIST SP 800-232 Ascon-Hash256, 32-byte output"
    ),
    (
        asx,
        Kind::AsconXof,
        "ascon-xof128",
        "Final NIST Ascon-XOF128, 64-byte output"
    ),
    (
        ascx,
        Kind::AsconCxof,
        "ascon-cxof128",
        "Final NIST Ascon-CXOF128, fixed 32-byte customization and 64-byte output"
    ),
    (
        ccsf,
        Kind::Seal(Algorithm::ChaCha, false),
        "chachapoly-seal-fresh",
        "ChaCha20-Poly1305 detached seal including fresh key and buffer restore"
    ),
    (
        ccsp,
        Kind::Seal(Algorithm::ChaCha, true),
        "chachapoly-seal-prepared",
        "ChaCha20-Poly1305 detached seal, retained key, includes buffer restore"
    ),
    (
        ccof,
        Kind::Open(Algorithm::ChaCha, false),
        "chachapoly-open-fresh",
        "ChaCha20-Poly1305 open including fresh key/restore; failed body wiped"
    ),
    (
        ccop,
        Kind::Open(Algorithm::ChaCha, true),
        "chachapoly-open-prepared",
        "ChaCha20-Poly1305 open retained key/restore; valid/invalid/mixed tags"
    ),
    (
        xsf,
        Kind::Seal(Algorithm::XChaCha, false),
        "xchachapoly-seal-fresh",
        "XChaCha20-Poly1305 detached seal including fresh key and restore"
    ),
    (
        xsp,
        Kind::Seal(Algorithm::XChaCha, true),
        "xchachapoly-seal-prepared",
        "XChaCha20-Poly1305 seal retained key, includes restore"
    ),
    (
        xof,
        Kind::Open(Algorithm::XChaCha, false),
        "xchachapoly-open-fresh",
        "XChaCha20-Poly1305 open including key/restore; failed body wiped"
    ),
    (
        xop,
        Kind::Open(Algorithm::XChaCha, true),
        "xchachapoly-open-prepared",
        "XChaCha20-Poly1305 open retained key/restore; valid/invalid/mixed tags"
    ),
    (
        g128sf,
        Kind::Seal(Algorithm::Gcm128, false),
        "aes128gcm-seal-fresh",
        "AES-128-GCM seal including fresh key schedule and restore"
    ),
    (
        g128sp,
        Kind::Seal(Algorithm::Gcm128, true),
        "aes128gcm-seal-prepared",
        "AES-128-GCM seal retained key schedule plus restore"
    ),
    (
        g128of,
        Kind::Open(Algorithm::Gcm128, false),
        "aes128gcm-open-fresh",
        "AES-128-GCM open including key schedule/restore; failed body wiped"
    ),
    (
        g128op,
        Kind::Open(Algorithm::Gcm128, true),
        "aes128gcm-open-prepared",
        "AES-128-GCM open retained key/restore; valid/invalid/mixed tags"
    ),
    (
        g256sf,
        Kind::Seal(Algorithm::Gcm256, false),
        "aes256gcm-seal-fresh",
        "AES-256-GCM seal including fresh key schedule and restore"
    ),
    (
        g256sp,
        Kind::Seal(Algorithm::Gcm256, true),
        "aes256gcm-seal-prepared",
        "AES-256-GCM seal retained key schedule plus restore"
    ),
    (
        g256of,
        Kind::Open(Algorithm::Gcm256, false),
        "aes256gcm-open-fresh",
        "AES-256-GCM open including key schedule/restore; failed body wiped"
    ),
    (
        g256op,
        Kind::Open(Algorithm::Gcm256, true),
        "aes256gcm-open-prepared",
        "AES-256-GCM open retained key/restore; valid/invalid/mixed tags"
    ),
    (
        s128sf,
        Kind::Seal(Algorithm::Siv128, false),
        "aes128gcmsiv-seal-fresh",
        "RFC 8452 AES-128-GCM-SIV seal including key setup and restore"
    ),
    (
        s128sp,
        Kind::Seal(Algorithm::Siv128, true),
        "aes128gcmsiv-seal-prepared",
        "AES-128-GCM-SIV seal retained key schedule plus restore"
    ),
    (
        s128of,
        Kind::Open(Algorithm::Siv128, false),
        "aes128gcmsiv-open-fresh",
        "AES-128-GCM-SIV open including key/restore; failed body wiped"
    ),
    (
        s128op,
        Kind::Open(Algorithm::Siv128, true),
        "aes128gcmsiv-open-prepared",
        "AES-128-GCM-SIV open retained key/restore; valid/invalid/mixed tags"
    ),
    (
        s256sf,
        Kind::Seal(Algorithm::Siv256, false),
        "aes256gcmsiv-seal-fresh",
        "RFC 8452 AES-256-GCM-SIV seal including key setup and restore"
    ),
    (
        s256sp,
        Kind::Seal(Algorithm::Siv256, true),
        "aes256gcmsiv-seal-prepared",
        "AES-256-GCM-SIV seal retained key schedule plus restore"
    ),
    (
        s256of,
        Kind::Open(Algorithm::Siv256, false),
        "aes256gcmsiv-open-fresh",
        "AES-256-GCM-SIV open including key/restore; failed body wiped"
    ),
    (
        s256op,
        Kind::Open(Algorithm::Siv256, true),
        "aes256gcmsiv-open-prepared",
        "AES-256-GCM-SIV open retained key/restore; valid/invalid/mixed tags"
    ),
    (
        assf,
        Kind::Seal(Algorithm::Ascon, false),
        "ascon-seal-fresh",
        "Final NIST Ascon-AEAD128 seal including key-word setup and restore"
    ),
    (
        assp,
        Kind::Seal(Algorithm::Ascon, true),
        "ascon-seal-prepared",
        "Final NIST Ascon-AEAD128 seal retained key plus restore"
    ),
    (
        asof,
        Kind::Open(Algorithm::Ascon, false),
        "ascon-open-fresh",
        "Final NIST Ascon-AEAD128 open including key/restore; failed body wiped"
    ),
    (
        asop,
        Kind::Open(Algorithm::Ascon, true),
        "ascon-open-prepared",
        "Final NIST Ascon-AEAD128 open retained key/restore; valid/invalid/mixed tags"
    ),
    (
        asus,
        Kind::Seal(Algorithm::AsconUnrolled, true),
        "ascon-seal-unrolled",
        "Same final Ascon-AEAD128 with explicit permutation unrolling; retained key/restore"
    ),
    (
        asuo,
        Kind::Open(Algorithm::AsconUnrolled, true),
        "ascon-open-unrolled",
        "Same final Ascon-AEAD128 unrolled open; retained key/restore, mixed tags"
    ),
);
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_cases_check_success_failure_and_reuse() {
        for case in cases() {
            for distinct in [false, true] {
                for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                    let prepared = (case.prepare)(&Params {
                        message_len: 128,
                        batch: 3,
                        seed: 31,
                        pattern,
                        distinct,
                    });
                    if case.id.ends_with("-records") && distinct {
                        assert!(prepared.is_err());
                        continue;
                    }
                    let mut f = prepared.unwrap();
                    f.run(0);
                    f.check().unwrap();
                    f.run(1);
                    f.check().unwrap();
                }
            }
        }
    }

    #[test]
    fn driver_counts_each_symmetric_cohort_once_through_batch500() {
        for count in [1, 8, 32, 128, 500] {
            for case in cases() {
                let mut fixture = (case.prepare)(&Params {
                    message_len: 128,
                    batch: count,
                    seed: 41,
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
    fn record_nonce_counters_do_not_repeat_between_cohorts() {
        for count in [1, 8, 32, 128, 500] {
            let mut seen = std::collections::BTreeSet::new();
            for iteration in [0, 1, u64::MAX] {
                for index in 0..count {
                    assert!(seen.insert(record_counter(iteration, count, index)));
                }
            }
        }
    }
}
