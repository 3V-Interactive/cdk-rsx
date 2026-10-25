//! AES-only candidates and matched varying-record controls.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_symmetric as s;
use core::hint::black_box;

#[derive(Clone, Copy)]
enum Algorithm {
    Gcm128,
    Gcm256,
    Siv128,
    Siv256,
}

enum Cipher {
    G128(s::Aes128Gcm),
    G256(s::Aes256Gcm),
    S128(s::Aes128GcmSiv),
    S256(s::Aes256GcmSiv),
    G128Candidate(s::Aes128GcmPrepared64),
    G256Candidate(s::Aes256GcmPrepared64),
    S128Candidate(s::Aes128GcmSivBatched),
    S256Candidate(s::Aes256GcmSivBatched),
}
impl Cipher {
    fn new(algorithm: Algorithm, candidate: bool, key: &[u8; 32]) -> Self {
        match (algorithm, candidate) {
            (Algorithm::Gcm128, false) => {
                Self::G128(s::Aes128Gcm::new(key[..16].try_into().unwrap()))
            }
            (Algorithm::Gcm256, false) => Self::G256(s::Aes256Gcm::new(key)),
            (Algorithm::Siv128, false) => {
                Self::S128(s::Aes128GcmSiv::new(key[..16].try_into().unwrap()))
            }
            (Algorithm::Siv256, false) => Self::S256(s::Aes256GcmSiv::new(key)),
            (Algorithm::Gcm128, true) => {
                Self::G128Candidate(s::Aes128GcmPrepared64::new(key[..16].try_into().unwrap()))
            }
            (Algorithm::Gcm256, true) => Self::G256Candidate(s::Aes256GcmPrepared64::new(key)),
            (Algorithm::Siv128, true) => {
                Self::S128Candidate(s::Aes128GcmSivBatched::new(key[..16].try_into().unwrap()))
            }
            (Algorithm::Siv256, true) => Self::S256Candidate(s::Aes256GcmSivBatched::new(key)),
        }
    }
    fn seal(&self, nonce: &[u8; 12], aad: &[u8], body: &mut [u8]) -> Result<[u8; 16], s::Error> {
        match self {
            Self::G128(c) => c.seal(nonce, aad, body),
            Self::G256(c) => c.seal(nonce, aad, body),
            Self::S128(c) => c.seal(nonce, aad, body),
            Self::S256(c) => c.seal(nonce, aad, body),
            Self::G128Candidate(c) => c.seal(nonce, aad, body),
            Self::G256Candidate(c) => c.seal(nonce, aad, body),
            Self::S128Candidate(c) => c.seal(nonce, aad, body),
            Self::S256Candidate(c) => c.seal(nonce, aad, body),
        }
    }
    fn open(
        &self,
        nonce: &[u8; 12],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), s::Error> {
        match self {
            Self::G128(c) => c.open(nonce, aad, body, tag),
            Self::G256(c) => c.open(nonce, aad, body, tag),
            Self::S128(c) => c.open(nonce, aad, body, tag),
            Self::S256(c) => c.open(nonce, aad, body, tag),
            Self::G128Candidate(c) => c.open(nonce, aad, body, tag),
            Self::G256Candidate(c) => c.open(nonce, aad, body, tag),
            Self::S128Candidate(c) => c.open(nonce, aad, body, tag),
            Self::S256Candidate(c) => c.open(nonce, aad, body, tag),
        }
    }
}

fn bytes(mut seed: u64, len: usize) -> Vec<u8> {
    (0..len)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as u8
        })
        .collect()
}

// 100/500 records and any u64 driver iteration need at most 73 bits. Nonces
// remain distinct across records and measured/warmup cohorts under one key.
fn record_nonce(iteration: u64, count: usize, index: usize) -> [u8; 12] {
    (iteration as u128 * count as u128 + index as u128).to_be_bytes()[4..]
        .try_into()
        .unwrap()
}

struct Item {
    key: [u8; 32],
    nonce: [u8; 12],
    aad: [u8; 32],
    plain: Vec<u8>,
    ciphertext: Vec<u8>,
    body: Vec<u8>,
    expected: Vec<u8>,
    tag: [u8; 16],
    expected_tag: [u8; 16],
    output_tag: [u8; 16],
    success: bool,
    expected_success: bool,
    prepared: Option<Box<Cipher>>,
}
struct Fixture {
    items: Vec<Item>,
    common: Option<Box<Cipher>>,
    algorithm: Algorithm,
    candidate: bool,
    fresh: bool,
    open: bool,
    records: bool,
    ran: bool,
}

fn prepare(
    p: &Params,
    algorithm: Algorithm,
    candidate: bool,
    fresh: bool,
    open: bool,
    records: bool,
) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0
        || p.batch > 500
        || p.message_len > 1024 * 1024
        || p.message_len
            .checked_mul(p.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err("AES fixture exceeds bounded bytes or batch 1..=500".into());
    }
    let mut items = Vec::with_capacity(p.batch);
    let mut common = None;
    for index in 0..p.batch {
        let seed = p
            .seed
            .wrapping_add(if p.distinct { index as u64 } else { 0 });
        let key = bytes(seed ^ 0x834df3871, 32).try_into().unwrap();
        let record_seed = if records {
            p.seed.wrapping_add(index as u64 + 1)
        } else {
            seed
        };
        let nonce = if records {
            record_nonce(0, p.batch, index)
        } else {
            bytes(record_seed ^ 0xf138daf27, 12).try_into().unwrap()
        };
        let aad: [u8; 32] = bytes(record_seed ^ 0xc9a781e, 32).try_into().unwrap();
        let plain = bytes(record_seed, p.message_len);
        let mut ciphertext = plain.clone();
        let expected_tag = Cipher::new(algorithm, false, &key)
            .seal(&nonce, &aad, &mut ciphertext)
            .unwrap();
        let valid = match p.pattern {
            Pattern::Valid => true,
            Pattern::Invalid => false,
            Pattern::Mixed => index % 2 == 0,
        };
        let expected_success = !open || valid;
        let expected = if open {
            if valid {
                plain.clone()
            } else {
                vec![0; plain.len()]
            }
        } else {
            ciphertext.clone()
        };
        let mut tag = expected_tag;
        if open && !valid {
            tag[if index % 2 == 0 { 0 } else { 15 }] ^= 1;
        }
        let prepared = if fresh {
            None
        } else if p.distinct {
            Some(Box::new(Cipher::new(algorithm, candidate, &key)))
        } else {
            if index == 0 {
                common = Some(Box::new(Cipher::new(algorithm, candidate, &key)));
            }
            None
        };
        items.push(Item {
            key,
            nonce,
            aad,
            plain: plain.clone(),
            ciphertext,
            body: plain,
            expected,
            tag,
            expected_tag,
            output_tag: [0; 16],
            success: false,
            expected_success,
            prepared,
        });
    }
    Ok(Box::new(Fixture {
        items,
        common,
        algorithm,
        candidate,
        fresh,
        open,
        records,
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
        for (index, item) in self.items.iter_mut().enumerate() {
            if self.records {
                item.nonce = record_nonce(iteration, count, index);
            }
            item.body.copy_from_slice(black_box(if self.open {
                &item.ciphertext
            } else {
                &item.plain
            }));
            let key = black_box(&item.key);
            let nonce = black_box(&item.nonce);
            let aad = black_box(&item.aad);
            let temporary;
            let cipher = if self.fresh {
                temporary = Cipher::new(self.algorithm, self.candidate, key);
                &temporary
            } else {
                self.common
                    .as_deref()
                    .or(item.prepared.as_deref())
                    .expect("prepared")
            };
            if self.open {
                item.success = cipher
                    .open(nonce, aad, &mut item.body, black_box(&item.tag))
                    .is_ok();
            } else {
                item.output_tag = cipher.seal(nonce, aad, &mut item.body).expect("bounded");
                item.success = true;
            }
            black_box(item.body.as_slice());
            black_box(item.output_tag);
            black_box(item.success);
            checksum = checksum.rotate_left(7)
                ^ u64::from_le_bytes(item.output_tag[..8].try_into().unwrap())
                ^ item.success as u64;
            if let Some(byte) = item.body.first() {
                checksum ^= *byte as u64;
            }
        }
        self.ran = true;
        checksum
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("AES fixture has not run".into());
        }
        for (index, item) in self.items.iter_mut().enumerate() {
            if self.records {
                item.expected.copy_from_slice(&item.plain);
                item.expected_tag = Cipher::new(self.algorithm, false, &item.key)
                    .seal(&item.nonce, &item.aad, &mut item.expected)
                    .unwrap();
            }
            if item.body != item.expected
                || item.success != item.expected_success
                || (!self.open && item.output_tag != item.expected_tag)
            {
                return Err(format!("AES complete output mismatch at record {index}"));
            }
        }
        Ok(())
    }
}

pub fn cases() -> Vec<Case> {
    // Fixed-tuple candidates match the existing symmetric cases' inputs and
    // restore/preparation boundary. Records always vary input/AAD/nonce;
    // distinct=false shares one key, distinct=true prepares a key per record.
    macro_rules! c {
        ($id:literal, $algorithm:ident, $fresh:expr, $open:expr) => {
            Case { id: $id, description: "Explicit AES software-hash/batched-derivation candidate; matches fixed-tuple upstream cases", prepare: |p| prepare(p, Algorithm::$algorithm, true, $fresh, $open, false) }
        };
    }
    macro_rules! r {
        ($id:literal, $algorithm:ident, $candidate:expr) => {
            Case { id: $id, description: "Varying input/AAD and advancing record nonces; distinct=false one prepared key, true key per record", prepare: |p| prepare(p, Algorithm::$algorithm, $candidate, false, false, true) }
        };
    }
    let mut cases = vec![
        c!("aes128gcm-seal-prepared64-fresh", Gcm128, true, false),
        c!("aes128gcm-seal-prepared64-prepared", Gcm128, false, false),
        c!("aes128gcm-open-prepared64-fresh", Gcm128, true, true),
        c!("aes128gcm-open-prepared64-prepared", Gcm128, false, true),
        c!("aes256gcm-seal-prepared64-fresh", Gcm256, true, false),
        c!("aes256gcm-seal-prepared64-prepared", Gcm256, false, false),
        c!("aes256gcm-open-prepared64-fresh", Gcm256, true, true),
        c!("aes256gcm-open-prepared64-prepared", Gcm256, false, true),
        c!("aes128gcmsiv-seal-batched-fresh", Siv128, true, false),
        c!("aes128gcmsiv-seal-batched-prepared", Siv128, false, false),
        c!("aes128gcmsiv-open-batched-fresh", Siv128, true, true),
        c!("aes128gcmsiv-open-batched-prepared", Siv128, false, true),
        c!("aes256gcmsiv-seal-batched-fresh", Siv256, true, false),
        c!("aes256gcmsiv-seal-batched-prepared", Siv256, false, false),
        c!("aes256gcmsiv-open-batched-fresh", Siv256, true, true),
        c!("aes256gcmsiv-open-batched-prepared", Siv256, false, true),
        r!("aes128gcm-seal-reference-records", Gcm128, false),
        r!("aes128gcm-seal-prepared64-records", Gcm128, true),
        r!("aes256gcm-seal-reference-records", Gcm256, false),
        r!("aes256gcm-seal-prepared64-records", Gcm256, true),
        r!("aes128gcmsiv-seal-reference-records", Siv128, false),
        r!("aes128gcmsiv-seal-batched-records", Siv128, true),
        r!("aes256gcmsiv-seal-reference-records", Siv256, false),
        r!("aes256gcmsiv-seal-batched-records", Siv256, true),
    ];
    cases.extend(hash_cases());
    cases
}

enum HashKey {
    GHash(s::GHashPrepared64),
    Polyval(s::PolyvalPrepared64),
}
impl HashKey {
    fn new(ghash: bool, key: &[u8; 16]) -> Self {
        if ghash {
            Self::GHash(s::GHashPrepared64::new(key))
        } else {
            Self::Polyval(s::PolyvalPrepared64::new(key))
        }
    }
    fn tag(&self, blocks: &[[u8; 16]]) -> [u8; 16] {
        match self {
            Self::GHash(key) => key.hash_blocks(blocks),
            Self::Polyval(key) => key.hash_blocks(blocks),
        }
    }
}
struct HashItem {
    key: [u8; 16],
    blocks: Vec<[u8; 16]>,
    prepared: Option<HashKey>,
    expected: [u8; 16],
    output: [u8; 16],
}
struct HashFixture {
    items: Vec<HashItem>,
    ghash: bool,
    fresh: bool,
    ran: bool,
}
impl Operation for HashFixture {
    fn operations_per_run(&self) -> usize {
        self.items.len()
    }
    fn run(&mut self, _: u64) -> u64 {
        let mut checksum = 0u64;
        for item in &mut self.items {
            item.output = if self.fresh {
                HashKey::new(self.ghash, black_box(&item.key)).tag(black_box(&item.blocks))
            } else {
                item.prepared.as_ref().unwrap().tag(black_box(&item.blocks))
            };
            black_box(item.output);
            checksum =
                checksum.rotate_left(7) ^ u64::from_le_bytes(item.output[..8].try_into().unwrap());
        }
        self.ran = true;
        checksum
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("AES hash fixture has not run".into());
        }
        if self.items.iter().any(|item| item.output != item.expected) {
            return Err("AES prepared hash mismatch".into());
        }
        Ok(())
    }
}
fn prepare_hash(p: &Params, ghash: bool, fresh: bool) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0
        || p.batch > 500
        || p.message_len == 0
        || p.message_len % 16 != 0
        || p.message_len > 1024 * 1024
        || p.message_len
            .checked_mul(p.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err(
            "AES hash fixture needs bounded complete 16-byte blocks and batch 1..=500".into(),
        );
    }
    let items = (0..p.batch)
        .map(|index| {
            let seed = p
                .seed
                .wrapping_add(if p.distinct { index as u64 } else { 0 });
            let key: [u8; 16] = bytes(seed ^ 0x834df3871, 16).try_into().unwrap();
            let blocks: Vec<[u8; 16]> = bytes(seed, p.message_len)
                .chunks_exact(16)
                .map(|b| b.try_into().unwrap())
                .collect();
            let expected = if ghash {
                s::ghash(&key, &blocks)
            } else {
                s::polyval(&key, &blocks)
            };
            HashItem {
                key,
                blocks,
                expected,
                output: [0; 16],
                prepared: if fresh {
                    None
                } else {
                    Some(HashKey::new(ghash, &key))
                },
            }
        })
        .collect();
    Ok(Box::new(HashFixture {
        items,
        ghash,
        fresh,
        ran: false,
    }))
}
fn hash_cases() -> Vec<Case> {
    vec![
        Case {
            id: "ghash-blocks-prepared64-fresh",
            description: "Raw GHASH constant-time prepared64 arithmetic including key decomposition",
            prepare: |p| prepare_hash(p, true, true),
        },
        Case {
            id: "ghash-blocks-prepared64-prepared",
            description: "Raw GHASH constant-time prepared64 arithmetic with retained key decomposition",
            prepare: |p| prepare_hash(p, true, false),
        },
        Case {
            id: "polyval-blocks-prepared64-fresh",
            description: "Raw POLYVAL constant-time prepared64 arithmetic including key decomposition",
            prepare: |p| prepare_hash(p, false, true),
        },
        Case {
            id: "polyval-blocks-prepared64-prepared",
            description: "Raw POLYVAL constant-time prepared64 arithmetic with retained key decomposition",
            prepare: |p| prepare_hash(p, false, false),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes_candidates_execute_exact_100_record_calls_at_primary_sizes() {
        for case in cases() {
            for message_len in [32, 128, 512, 2048] {
                for distinct in [false, true] {
                    for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                        let mut fixture = (case.prepare)(&Params {
                            message_len,
                            batch: 100,
                            seed: 31,
                            pattern,
                            distinct,
                        })
                        .unwrap();
                        assert_eq!(fixture.operations_per_run(), 100);
                        // One invocation performs exactly 100 logical records;
                        // warm and measured cohorts use monotonically increasing
                        // nonces in the explicit varying-record populations.
                        for iteration in [0, 1] {
                            fixture.run(iteration);
                            fixture.check().unwrap_or_else(|e| {
                                panic!("{} len{message_len} distinct{distinct}: {e}", case.id)
                            });
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn records_have_distinct_inputs_and_nonces_independent_of_key_population() {
        for distinct in [false, true] {
            let params = Params {
                message_len: 32,
                batch: 100,
                seed: 31,
                pattern: Pattern::Valid,
                distinct,
            };
            let mut previous_key = None;
            let mut nonces = std::collections::BTreeSet::new();
            for index in 0..params.batch {
                let seed = params.seed + if distinct { index as u64 } else { 0 };
                let key = bytes(seed ^ 0x834df3871, 32);
                if let Some(old) = previous_key {
                    assert_eq!(key == old, !distinct);
                }
                previous_key = Some(key);
                for iteration in [0, 1, u64::MAX] {
                    assert!(nonces.insert(record_nonce(iteration, params.batch, index)));
                }
            }
        }
    }
}
