//! Matched-layout BLAKE3 derive_key fixed64 controls. All N user outputs are
//! retained and checked; four-way tails process only the actual remaining rows.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params};
use cdk_rsx_crypto_hash::{self as h, blake_candidates::user_derive4 as direct, user_kdf as k};
use std::hint::black_box;
use zeroize::Zeroize;

#[derive(Clone, Copy)]
enum Mode {
    Generic,
    Direct,
    ContextDirect,
    ContextGeneric,
}

#[derive(Clone, Copy)]
enum Population {
    DistinctSecret,
    SharedMaster,
}

struct Fixture {
    mode: Mode,
    secrets: Vec<[u8; 32]>,
    ids: Vec<[u8; 32]>,
    expected: Vec<[u8; 32]>,
    outputs: Vec<[u8; 32]>,
    ran: bool,
}

fn erase(bytes: &mut [u8]) {
    for byte in bytes {
        // SAFETY: the slice is initialized and exclusively borrowed. Every
        // volatile byte write is in bounds, and zero is a valid u8 value.
        unsafe { core::ptr::write_volatile(byte, 0) };
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}
impl Drop for Fixture {
    fn drop(&mut self) {
        for buffers in [&mut self.secrets, &mut self.expected, &mut self.outputs] {
            for bytes in buffers {
                erase(bytes);
            }
        }
    }
}

fn fill(mut seed: u64) -> [u8; 32] {
    core::array::from_fn(|_| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u8
    })
}

fn reference(secret: &[u8; 32], id: &[u8; 32]) -> [u8; 32] {
    let mut hasher = h::blake3::Hasher::new_derive_key_portable(k::USER_KEY_DOMAIN);
    hasher.update(secret);
    hasher.update(id);
    *hasher.finalize().as_bytes()
}

fn fixture(p: &Params, population: Population, mode: Mode) -> Result<Fixture, String> {
    if p.message_len != 32 || p.batch == 0 || p.batch > 500 {
        return Err("BLAKE3 user derive requires ID32 and 1..=500 actual users".into());
    }
    let mut secrets = Vec::with_capacity(p.batch);
    let mut ids = Vec::with_capacity(p.batch);
    let mut expected = Vec::with_capacity(p.batch);
    for index in 0..p.batch {
        // Both populations retain ad391's raw-input contract. Shared master
        // selects index0; every derivation still processes its full secret||ID
        // independently. All modes retain the same four Vec allocations.
        let secret_index = match population {
            Population::DistinctSecret => index as u64,
            Population::SharedMaster => 0,
        };
        let secret = fill((p.seed ^ 0xc127_893e_568b_23a9).wrapping_add(secret_index));
        let mut id = [0; 32];
        id[..8].copy_from_slice(&p.seed.to_be_bytes());
        id[24..].copy_from_slice(&(if p.distinct { index as u64 + 1 } else { 1 }).to_be_bytes());
        expected.push(reference(&secret, &id));
        secrets.push(secret);
        ids.push(id);
    }
    Ok(Fixture {
        mode,
        secrets,
        ids,
        expected,
        outputs: vec![[0; 32]; p.batch],
        ran: false,
    })
}

impl Fixture {
    fn generic(&mut self) {
        let context = k::Blake3UserKey::fixed_public_domain();
        let mut index = 0;
        while index + 4 <= self.secrets.len() {
            let output: &mut [[u8; 32]; 4] =
                self.outputs[index..index + 4].as_mut().try_into().unwrap();
            black_box(&context).derive4(
                black_box(core::array::from_fn(|i| &self.secrets[index + i])),
                black_box(core::array::from_fn(|i| &self.ids[index + i])),
                black_box(output),
            );
            index += 4;
        }
        while index < self.secrets.len() {
            self.outputs[index] = black_box(&context)
                .derive(black_box(&self.secrets[index]), black_box(&self.ids[index]));
            index += 1;
        }
    }

    fn direct(&mut self) {
        let mut index = 0;
        while index + 4 <= self.secrets.len() {
            let output: &mut [[u8; 32]; 4] =
                self.outputs[index..index + 4].as_mut().try_into().unwrap();
            direct::derive4(
                black_box(core::array::from_fn(|i| &self.secrets[index + i])),
                black_box(core::array::from_fn(|i| &self.ids[index + i])),
                black_box(output),
            );
            index += 4;
        }
        if index != self.secrets.len() {
            // Only actual tail users take the existing complete scalar path.
            // N100 is25 independent four-user groups, with no context object.
            let context = k::Blake3UserKey::fixed_public_domain();
            while index < self.secrets.len() {
                self.outputs[index] = black_box(&context)
                    .derive(black_box(&self.secrets[index]), black_box(&self.ids[index]));
                index += 1;
            }
        }
    }

    fn contextual(&mut self, direct_parts: bool) {
        // Public domain hashing, context construction/drop, every user
        // derivation and all tail material handling occur inside this run.
        let context = h::blake_candidates::Blake3DeriveKey::new(black_box(k::USER_KEY_DOMAIN));
        let mut index = 0;
        while index + 4 <= self.secrets.len() {
            let output: &mut [[u8; 32]; 4] =
                self.outputs[index..index + 4].as_mut().try_into().unwrap();
            if direct_parts {
                black_box(&context).derive_parts4(
                    black_box(core::array::from_fn(|i| &self.secrets[index + i])),
                    black_box(core::array::from_fn(|i| &self.ids[index + i])),
                    black_box(output),
                );
            } else {
                let mut material = [[0; 64]; 4];
                for lane in 0..4 {
                    material[lane][..32].copy_from_slice(black_box(&self.secrets[index + lane]));
                    material[lane][32..].copy_from_slice(black_box(&self.ids[index + lane]));
                }
                black_box(&context).derive4(
                    black_box(material.each_ref().map(|bytes| bytes.as_slice())),
                    black_box(output),
                );
                material.zeroize();
            }
            index += 4;
        }
        while index < self.secrets.len() {
            let mut material = [0; 64];
            material[..32].copy_from_slice(black_box(&self.secrets[index]));
            material[32..].copy_from_slice(black_box(&self.ids[index]));
            self.outputs[index] = black_box(&context).derive64(black_box(&material));
            erase(&mut material);
            index += 1;
        }
    }
}

impl Operation for Fixture {
    fn operations_per_run(&self) -> usize {
        self.secrets.len()
    }
    fn run(&mut self, _iteration: u64) -> u64 {
        match self.mode {
            Mode::Generic => self.generic(),
            Mode::Direct => self.direct(),
            Mode::ContextDirect => self.contextual(true),
            Mode::ContextGeneric => self.contextual(false),
        }
        let mut checksum = 0u64;
        for output in &self.outputs {
            let output = black_box(output);
            checksum =
                checksum.rotate_left(7) ^ u64::from_le_bytes(output[..8].try_into().unwrap());
        }
        self.ran = true;
        checksum
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("BLAKE3 user SIMD cohort has not run".into());
        }
        for (index, (actual, expected)) in self.outputs.iter().zip(&self.expected).enumerate() {
            if actual != expected {
                return Err(format!("BLAKE3 user SIMD mismatch at row{index}"));
            }
        }
        Ok(())
    }
}

fn distinct_generic(p: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(
        p,
        Population::DistinctSecret,
        Mode::Generic,
    )?))
}
fn distinct_direct(p: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(
        p,
        Population::DistinctSecret,
        Mode::Direct,
    )?))
}
fn shared_generic(p: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(
        p,
        Population::SharedMaster,
        Mode::Generic,
    )?))
}
fn shared_direct(p: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(
        p,
        Population::SharedMaster,
        Mode::Direct,
    )?))
}
fn distinct_contextual(p: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(
        p,
        Population::DistinctSecret,
        Mode::ContextDirect,
    )?))
}
fn shared_contextual(p: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(
        p,
        Population::SharedMaster,
        Mode::ContextDirect,
    )?))
}

fn distinct_contextual_generic(p: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(
        p,
        Population::DistinctSecret,
        Mode::ContextGeneric,
    )?))
}
fn shared_contextual_generic(p: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(fixture(
        p,
        Population::SharedMaster,
        Mode::ContextGeneric,
    )?))
}

// The root owner registers this leaf's grouped IDs. No shared
// registry, SDK runtime or selected default is modified by this candidate.
pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "user-key.blake3-derive.distinct-secret.domain-in-call-generic-paired-simd4",
            description: "Standard BLAKE3 derive_key: distinct secret32/ID32; public application domain hashed once inside call, generic joined-material control; matched four-Vec layout",
            prepare: distinct_contextual_generic,
        },
        Case {
            id: "user-key.blake3-derive.shared-master.domain-in-call-generic-paired-simd4",
            description: "Standard BLAKE3 derive_key: shared master32/ID32; public application domain hashed once inside call, generic joined-material control; matched four-Vec layout",
            prepare: shared_contextual_generic,
        },
        Case {
            id: "user-key.blake3-derive.distinct-secret.generic-paired-simd4",
            description: "Standard BLAKE3 derive_key(rsx.user-key.v1, secret32||ID32): existing generic SIMD4, fixed public context; direct candidate's identical fixture layout",
            prepare: distinct_generic,
        },
        Case {
            id: "user-key.blake3-derive.distinct-secret.direct-parts-simd4",
            description: if direct::uses_wasm_simd() {
                "Standard BLAKE3 derive_key: direct secret32/ID32 loads, fixed public context WORDS, four DISTINCT users per Wasm SIMD group; full scalar tails"
            } else {
                "Standard BLAKE3 derive_key: direct secret32/ID32 loads, SCALAR four-lane model (Wasm SIMD NOT selected); full scalar tails"
            },
            prepare: distinct_direct,
        },
        Case {
            id: "user-key.blake3-derive.shared-master.generic-paired-simd4",
            description: "Standard BLAKE3 derive_key(rsx.user-key.v1, master32||ID32): existing generic SIMD4; one shared master, independent per-user outputs, matched four-Vec layout",
            prepare: shared_generic,
        },
        Case {
            id: "user-key.blake3-derive.shared-master.direct-parts-simd4",
            description: if direct::uses_wasm_simd() {
                "Standard BLAKE3 derive_key: one shared master32, canonical ID32; four independent users per Wasm SIMD group; no secret-prefix cache; full scalar tails"
            } else {
                "Standard BLAKE3 derive_key: one shared master32, canonical ID32; SCALAR four-lane model (Wasm SIMD NOT selected); no secret-prefix cache; full scalar tails"
            },
            prepare: shared_direct,
        },
        Case {
            id: "user-key.blake3-derive.distinct-secret.domain-in-call-direct-parts-simd4",
            description: "Standard BLAKE3 derive_key: distinct secret32/ID32; application domain prepared once INSIDE run; borrowed parts per SIMD4 group, complete scalar tails; no secret cache",
            prepare: distinct_contextual,
        },
        Case {
            id: "user-key.blake3-derive.shared-master.domain-in-call-direct-parts-simd4",
            description: "Standard BLAKE3 derive_key: shared master32/ID32; application domain prepared once INSIDE run; borrowed parts per SIMD4 group, complete scalar tails; no secret cache",
            prepare: shared_contextual,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_crypto_bench_api::Pattern;
    fn params(batch: usize) -> Params {
        Params {
            message_len: 32,
            batch,
            seed: 0x2468_1234,
            distinct: true,
            pattern: Pattern::Valid,
        }
    }

    #[test]
    fn primary100_has_distinct_inputs_and_complete_output_checks() {
        for population in [Population::DistinctSecret, Population::SharedMaster] {
            for mode in [
                Mode::Generic,
                Mode::Direct,
                Mode::ContextDirect,
                Mode::ContextGeneric,
            ] {
                let mut fixture = fixture(&params(100), population, mode).unwrap();
                assert_eq!(
                    fixture
                        .secrets
                        .iter()
                        .collect::<std::collections::BTreeSet<_>>()
                        .len(),
                    match population {
                        Population::DistinctSecret => 100,
                        Population::SharedMaster => 1,
                    }
                );
                assert_eq!(
                    fixture
                        .ids
                        .iter()
                        .collect::<std::collections::BTreeSet<_>>()
                        .len(),
                    100
                );
                assert!(fixture.check().is_err());
                fixture.run(0);
                fixture.check().unwrap();
                assert_eq!(
                    fixture
                        .outputs
                        .iter()
                        .collect::<std::collections::BTreeSet<_>>()
                        .len(),
                    100
                );
                fixture.outputs[99][31] ^= 1;
                assert!(fixture.check().is_err());
            }
        }
    }

    #[test]
    fn second_call_changes_every_user_without_secret_context_or_result_reuse() {
        for population in [Population::DistinctSecret, Population::SharedMaster] {
            for mode in [
                Mode::Generic,
                Mode::Direct,
                Mode::ContextDirect,
                Mode::ContextGeneric,
            ] {
                let mut fixture = fixture(&params(100), population, mode).unwrap();
                fixture.run(0);
                fixture.check().unwrap();
                let previous = fixture.outputs.clone();
                for i in 0..100 {
                    fixture.secrets[i][31] ^= 0x80;
                    fixture.ids[i][15] ^= 1;
                    fixture.expected[i] = reference(&fixture.secrets[i], &fixture.ids[i]);
                }
                fixture.run(1);
                fixture.check().unwrap();
                for i in 0..100 {
                    assert_ne!(previous[i], fixture.outputs[i]);
                }
                assert_eq!(
                    fixture
                        .outputs
                        .iter()
                        .collect::<std::collections::BTreeSet<_>>()
                        .len(),
                    100
                );
                if matches!(population, Population::SharedMaster) {
                    assert!(
                        fixture
                            .secrets
                            .iter()
                            .all(|secret| secret == &fixture.secrets[0])
                    );
                }
            }
        }
    }
}
