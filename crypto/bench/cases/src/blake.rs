//! BLAKE candidates: identical complete inputs, retained complete outputs, and
//! exactly one cohort per driver invocation. Fixture construction is untimed.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params};
use cdk_rsx_crypto_hash::{self as h, blake_candidates as b};
use std::hint::black_box;

const CONTEXT: &str = "newstack crypto benchmark 2026-10-25 key derivation";

#[derive(Clone, Copy)]
enum Kind {
    B3Direct,
    B3DirectPortable,
    B3KeyedDirect,
    B3KeyedDirectPortable,
    B3DeriveDirect,
    B3DeriveDirectPortable,
    B3Four,
    B3KeyedFour,
    B3DeriveFour,
    B2Direct,
    B2KeyedDirect,
    B2PreparedDirect,
    B2Four,
    B2KeyedFour,
    B2PreparedFour,
}

enum Prepared {
    None,
    B2(Vec<b::Blake2sDirectKey>),
    B3(b::Blake3DeriveKey),
}

struct Fixture {
    kind: Kind,
    inputs: Vec<Vec<u8>>,
    keys: Vec<[u8; 32]>,
    expected: Vec<[u8; 32]>,
    outputs: Vec<[u8; 32]>,
    prepared: Prepared,
    distinct: bool,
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

fn prepare(params: &Params, kind: Kind) -> Result<Box<dyn Operation>, String> {
    if params.batch == 0
        || params.batch > 500
        || params.message_len > 1024 * 1024
        || params
            .message_len
            .checked_mul(params.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err("BLAKE fixture exceeds bounded size or batch 1..=500".into());
    }
    let mut inputs = Vec::with_capacity(params.batch);
    let mut keys = Vec::with_capacity(params.batch);
    let mut expected = Vec::with_capacity(params.batch);
    for i in 0..params.batch {
        let seed = params
            .seed
            .wrapping_add(if params.distinct { i as u64 } else { 0 });
        let input = fill(seed, params.message_len);
        let key: [u8; 32] = fill(seed ^ 0xa8a6f1932319, 32).try_into().unwrap();
        expected.push(match kind {
            Kind::B3Direct | Kind::B3DirectPortable | Kind::B3Four => {
                *h::blake3::hash(&input).as_bytes()
            }
            Kind::B3KeyedDirect | Kind::B3KeyedDirectPortable | Kind::B3KeyedFour => {
                *h::blake3::keyed_hash(&key, &input).as_bytes()
            }
            Kind::B3DeriveDirect | Kind::B3DeriveDirectPortable | Kind::B3DeriveFour => {
                h::blake3::derive_key(CONTEXT, &input)
            }
            Kind::B2Direct | Kind::B2Four => h::blake2s(&input),
            _ => h::blake2s_keyed(&key, &input).unwrap(),
        });
        inputs.push(input);
        keys.push(key);
    }
    let prepared = match kind {
        Kind::B2PreparedDirect | Kind::B2PreparedFour => {
            let count = if params.distinct { params.batch } else { 1 };
            Prepared::B2(
                keys[..count]
                    .iter()
                    .map(|key| b::Blake2sDirectKey::new(key).unwrap())
                    .collect(),
            )
        }
        Kind::B3DeriveFour => Prepared::B3(b::Blake3DeriveKey::new(CONTEXT)),
        _ => Prepared::None,
    };
    Ok(Box::new(Fixture {
        kind,
        inputs,
        keys,
        expected,
        outputs: vec![[0; 32]; params.batch],
        prepared,
        distinct: params.distinct,
        ran: false,
    }))
}

impl Fixture {
    fn scalar(&mut self, i: usize) {
        let input = black_box(self.inputs[i].as_slice());
        let key = black_box(&self.keys[i]);
        self.outputs[i] = match self.kind {
            Kind::B3Direct | Kind::B3Four => *h::blake3::hash(input).as_bytes(),
            Kind::B3DirectPortable => *h::blake3::hash_portable(input).as_bytes(),
            Kind::B3KeyedDirect | Kind::B3KeyedFour => {
                *h::blake3::keyed_hash(key, input).as_bytes()
            }
            Kind::B3KeyedDirectPortable => *h::blake3::keyed_hash_portable(key, input).as_bytes(),
            Kind::B3DeriveDirect => h::blake3::derive_key(CONTEXT, input),
            Kind::B3DeriveDirectPortable => h::blake3::derive_key_portable(CONTEXT, input),
            Kind::B3DeriveFour => {
                let Prepared::B3(context) = &self.prepared else {
                    unreachable!()
                };
                black_box(context).derive(input)
            }
            Kind::B2Direct | Kind::B2Four => b::blake2s_direct(input),
            Kind::B2KeyedDirect | Kind::B2KeyedFour => b::blake2s_direct_keyed(key, input).unwrap(),
            Kind::B2PreparedDirect | Kind::B2PreparedFour => {
                let Prepared::B2(keys) = &self.prepared else {
                    unreachable!()
                };
                black_box(&keys[if self.distinct { i } else { 0 }]).tag(input)
            }
        };
    }
}

impl Operation for Fixture {
    fn operations_per_run(&self) -> usize {
        self.inputs.len()
    }

    fn run(&mut self, _iteration: u64) -> u64 {
        let mut i = 0;
        if matches!(
            self.kind,
            Kind::B3Four
                | Kind::B3KeyedFour
                | Kind::B3DeriveFour
                | Kind::B2Four
                | Kind::B2KeyedFour
                | Kind::B2PreparedFour
        ) {
            while i + 4 <= self.inputs.len() {
                let inputs = black_box(core::array::from_fn(|j| self.inputs[i + j].as_slice()));
                let keys = black_box(core::array::from_fn(|j| &self.keys[i + j]));
                let output: &mut [[u8; 32]; 4] = (&mut self.outputs[i..i + 4]).try_into().unwrap();
                match self.kind {
                    Kind::B3Four => b::blake3_hash4(inputs, black_box(output)),
                    Kind::B3KeyedFour => b::blake3_keyed_hash4(keys, inputs, black_box(output)),
                    Kind::B3DeriveFour => {
                        let Prepared::B3(context) = &self.prepared else {
                            unreachable!()
                        };
                        black_box(context).derive4(inputs, black_box(output));
                    }
                    Kind::B2Four => b::blake2s_hash4(inputs, black_box(output)),
                    Kind::B2KeyedFour => b::blake2s_keyed_hash4(
                        keys.map(|key| key.as_slice()),
                        inputs,
                        black_box(output),
                    )
                    .unwrap(),
                    Kind::B2PreparedFour => {
                        let Prepared::B2(keys) = &self.prepared else {
                            unreachable!()
                        };
                        let keys = black_box(core::array::from_fn(|j| {
                            &keys[if self.distinct { i + j } else { 0 }]
                        }));
                        b::blake2s_prepared_hash4(keys, inputs, black_box(output));
                    }
                    _ => unreachable!(),
                }
                i += 4;
            }
        }
        while i < self.inputs.len() {
            self.scalar(i);
            i += 1;
        }
        let mut checksum = 0u64;
        for output in &self.outputs {
            let observed = black_box(output);
            checksum =
                checksum.rotate_left(7) ^ u64::from_le_bytes(observed[..8].try_into().unwrap());
        }
        self.ran = true;
        checksum
    }

    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("BLAKE cohort has not run".into());
        }
        for (i, (actual, expected)) in self.outputs.iter().zip(&self.expected).enumerate() {
            if actual != expected {
                return Err(format!("BLAKE output mismatch at item {i}"));
            }
        }
        Ok(())
    }
}

macro_rules! definitions {
    ($(($function:ident, $variant:ident, $id:literal, $description:literal)),* $(,)?) => {
        $(fn $function(p: &Params) -> Result<Box<dyn Operation>, String> { prepare(p, Kind::$variant) })*
        pub fn cases() -> Vec<Case> { vec![$(Case { id: $id, description: $description, prepare: $function }),*] }
    }
}

definitions!(
    (
        b3,
        B3Direct,
        "blake3-direct-selected",
        "BLAKE3 upstream complete-message helper, selected backend; no streaming Hasher"
    ),
    (
        b3p,
        B3DirectPortable,
        "blake3-direct-portable",
        "BLAKE3 identical complete-message helper, explicit portable backend"
    ),
    (
        b3k,
        B3KeyedDirect,
        "blake3-keyed-direct-selected",
        "Keyed BLAKE3 complete-message helper, including key word preparation"
    ),
    (
        b3kp,
        B3KeyedDirectPortable,
        "blake3-keyed-direct-portable",
        "Keyed BLAKE3 identical complete-message helper, explicit portable backend"
    ),
    (
        b3d,
        B3DeriveDirect,
        "blake3-derive-direct-selected",
        "Standard BLAKE3 derive-key complete-message helper, including context hashing"
    ),
    (
        b3dp,
        B3DeriveDirectPortable,
        "blake3-derive-direct-portable",
        "Standard BLAKE3 complete derive-key including context hashing, explicit portable"
    ),
    (
        b3four,
        B3Four,
        "blake3-simd4",
        "Four independent BLAKE3 hashes per packed Wasm SIMD group through 2048 bytes; caller outputs, upstream fallback"
    ),
    (
        b3kfour,
        B3KeyedFour,
        "blake3-keyed-simd4",
        "Four independent keyed BLAKE3 hashes, distinct keys allowed; packed Wasm SIMD through 2048 bytes"
    ),
    (
        b3dfour,
        B3DeriveFour,
        "blake3-derive-simd4-prepared",
        "Standard BLAKE3 derive-key with retained context key, four independent materials per packed Wasm SIMD group"
    ),
    (
        b2,
        B2Direct,
        "blake2s-direct-scalar",
        "BLAKE2s-256 borrowed full blocks, scalar unrolled kernel, one padded final partial block"
    ),
    (
        b2k,
        B2KeyedDirect,
        "blake2s-keyed-direct-scalar",
        "Keyed BLAKE2s-256 direct scalar path including padded key block"
    ),
    (
        b2p,
        B2PreparedDirect,
        "blake2s-keyed-direct-prepared",
        "Keyed BLAKE2s-256 direct scalar path, retained post-key chaining state"
    ),
    (
        b2four,
        B2Four,
        "blake2s-simd4",
        "Four independent BLAKE2s hashes per packed Wasm SIMD group, borrowed inputs and caller outputs"
    ),
    (
        b2kfour,
        B2KeyedFour,
        "blake2s-keyed-simd4",
        "Four independent keyed BLAKE2s MACs per packed Wasm SIMD group including all key setups"
    ),
    (
        b2pfour,
        B2PreparedFour,
        "blake2s-keyed-simd4-prepared",
        "Four independent keyed BLAKE2s MACs per packed Wasm SIMD group, retained post-key chaining states"
    ),
);

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_crypto_bench_api::Pattern;

    #[test]
    fn all_blake_cases_retain_exact100_outputs_at_required_sizes() {
        for case in cases() {
            for message_len in [0, 32, 64, 128, 512, 1024, 2048, 8192] {
                for distinct in [false, true] {
                    let mut op = (case.prepare)(&Params {
                        message_len,
                        batch: 100,
                        seed: 17,
                        distinct,
                        pattern: Pattern::Valid,
                    })
                    .unwrap();
                    assert_eq!(op.operations_per_run(), 100, "{}", case.id);
                    assert!(op.check().is_err());
                    for iteration in 0..2 {
                        op.run(iteration);
                        op.check().unwrap();
                    }
                }
            }
        }
    }

    #[test]
    fn blake_cohorts_include_scalar_tails_and_maximum_batch() {
        for case in cases() {
            for batch in [1, 3, 4, 8, 99, 100, 128, 500] {
                let mut op = (case.prepare)(&Params {
                    message_len: 65,
                    batch,
                    seed: 37,
                    distinct: true,
                    pattern: Pattern::Mixed,
                })
                .unwrap();
                assert_eq!(op.operations_per_run(), batch, "{}", case.id);
                op.run(0);
                op.check().unwrap();
            }
        }
    }
}
