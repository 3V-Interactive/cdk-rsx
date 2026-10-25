//! Fixed user-key protocols. Raw synthetic IKM32/ID32 are staged, while every
//! domain preparation, material buffer, derivation and cleanup named by a case
//! executes inside run. All N complete 32-byte outputs are retained and checked.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params};
use cdk_rsx_crypto_hash::{self as h, user_kdf as k};
use std::hint::black_box;

#[derive(Clone, Copy)]
enum Population {
    DistinctSecret,
    SharedMaster,
}
#[derive(Clone, Copy)]
enum Mode {
    Fresh,
    InCall,
    InCallFour,
    Static,
    StaticFour,
    PrfReference,
    Prf,
    PrfFour,
}
struct Fixture {
    mode: Mode,
    secrets: Vec<[u8; 32]>,
    ids: Vec<[u8; 32]>,
    expected: Vec<[u8; 32]>,
    outputs: Vec<[u8; 32]>,
    ran: bool,
}

fn fill(mut seed: u64) -> [u8; 32] {
    core::array::from_fn(|_| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u8
    })
}

fn reference(mode: Mode, secret: &[u8; 32], id: &[u8; 32]) -> [u8; 32] {
    if matches!(mode, Mode::Prf | Mode::PrfFour | Mode::PrfReference) {
        let mut input = [0; 47];
        input[..15].copy_from_slice(k::USER_KEY_DOMAIN.as_bytes());
        input[15..].copy_from_slice(id);
        *h::blake3::keyed_hash(secret, &input).as_bytes()
    } else {
        let mut input = [0; 64];
        input[..32].copy_from_slice(secret);
        input[32..].copy_from_slice(id);
        h::blake3::derive_key(k::USER_KEY_DOMAIN, &input)
    }
}

fn prepare(p: &Params, population: Population, mode: Mode) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(prepare_fixture(p, population, mode)?))
}

fn prepare_fixture(p: &Params, population: Population, mode: Mode) -> Result<Fixture, String> {
    if p.message_len != 32 || p.batch == 0 || p.batch > 500 {
        return Err(
            "user-key cases require size32 (canonical ID32; actual IKM32||ID32 material64) and batch1..500".into(),
        );
    }
    let mut secrets = Vec::with_capacity(p.batch);
    let mut ids = Vec::with_capacity(p.batch);
    let mut expected = Vec::with_capacity(p.batch);
    for index in 0..p.batch {
        // Exact HKDF619 fixture contract: these are public synthetic,
        // preexisting X25532-representative bytes, not actual DH computations.
        let offset = if matches!(population, Population::DistinctSecret) {
            index as u64
        } else {
            0
        };
        let secret = fill((p.seed ^ 0xc127_893e_568b_23a9).wrapping_add(offset));
        let mut id = [0; 32];
        id[..8].copy_from_slice(&p.seed.to_be_bytes());
        id[24..].copy_from_slice(&(if p.distinct { index as u64 + 1 } else { 1 }).to_be_bytes());
        expected.push(reference(mode, &secret, &id));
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
    fn derive(&mut self, domain: &k::Blake3UserKey, four: bool) {
        let mut index = 0;
        if four {
            while index + 4 <= self.secrets.len() {
                let secrets = black_box(core::array::from_fn(|i| &self.secrets[index + i]));
                let ids = black_box(core::array::from_fn(|i| &self.ids[index + i]));
                let output: &mut [[u8; 32]; 4] =
                    (&mut self.outputs[index..index + 4]).try_into().unwrap();
                black_box(domain).derive4(secrets, ids, black_box(output));
                index += 4;
            }
        }
        while index < self.secrets.len() {
            self.outputs[index] = black_box(domain)
                .derive(black_box(&self.secrets[index]), black_box(&self.ids[index]));
            index += 1;
        }
    }

    fn prf(&mut self, four: bool) {
        let master = black_box(&self.secrets[0]);
        let mut index = 0;
        if four {
            while index + 4 <= self.ids.len() {
                let ids = black_box(core::array::from_fn(|i| &self.ids[index + i]));
                let output: &mut [[u8; 32]; 4] =
                    (&mut self.outputs[index..index + 4]).try_into().unwrap();
                k::blake3_uniform_master_user_prf4(master, ids, black_box(output));
                index += 4;
            }
        }
        while index < self.ids.len() {
            self.outputs[index] =
                k::blake3_uniform_master_user_prf(master, black_box(&self.ids[index]));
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
            Mode::Fresh => {
                for index in 0..self.secrets.len() {
                    self.outputs[index] = k::blake3_user_key_fresh(
                        black_box(&self.secrets[index]),
                        black_box(&self.ids[index]),
                    );
                }
            }
            Mode::InCall | Mode::InCallFour => {
                let domain = k::Blake3UserKey::prepare_public_domain();
                self.derive(&domain, matches!(self.mode, Mode::InCallFour));
            }
            Mode::Static | Mode::StaticFour => {
                let domain = k::Blake3UserKey::fixed_public_domain();
                self.derive(&domain, matches!(self.mode, Mode::StaticFour));
            }
            Mode::PrfReference => {
                for index in 0..self.secrets.len() {
                    self.outputs[index] = reference(
                        self.mode,
                        black_box(&self.secrets[index]),
                        black_box(&self.ids[index]),
                    );
                }
            }
            Mode::Prf | Mode::PrfFour => self.prf(matches!(self.mode, Mode::PrfFour)),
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
            return Err("user-key cohort has not run".into());
        }
        for (index, (actual, expected)) in self.outputs.iter().zip(&self.expected).enumerate() {
            if actual != expected {
                return Err(format!("user-key output mismatch at user{index}"));
            }
        }
        Ok(())
    }
}

macro_rules! definitions {
    ($(($function:ident, $population:ident, $mode:ident, $id:literal, $description:literal)),* $(,)?) => {
        $(fn $function(p: &Params) -> Result<Box<dyn Operation>, String> { prepare(p, Population::$population, Mode::$mode) })*
        pub fn cases() -> Vec<Case> { vec![$(Case { id: $id, description: $description, prepare: $function }),*] }
    }
}

definitions!(
    (
        distinct_fresh,
        DistinctSecret,
        Fresh,
        "user-key.blake3-derive.distinct-secret.fresh-context",
        "New protocol: standard BLAKE3 derive_key(domain, IKM32||ID32); distinct synthetic preexisting X25532 material; public domain hashed per user inside call"
    ),
    (
        distinct_call,
        DistinctSecret,
        InCall,
        "user-key.blake3-derive.distinct-secret.domain-in-call",
        "New protocol: distinct synthetic IKM32||ID32; public BLAKE3 derive domain prepared once inside call; one-block scalar user derivations"
    ),
    (
        distinct_call4,
        DistinctSecret,
        InCallFour,
        "user-key.blake3-derive.distinct-secret.domain-in-call-simd4",
        "New protocol: distinct synthetic IKM32||ID32; public derive domain prepared once inside call; four independent users per existing SIMD group"
    ),
    (
        distinct_static,
        DistinctSecret,
        Static,
        "user-key.blake3-derive.distinct-secret.fixed-public-domain",
        "New protocol: distinct synthetic IKM32||ID32; validated build-time public BLAKE3 context constant; one-block scalar user derivations"
    ),
    (
        distinct_static4,
        DistinctSecret,
        StaticFour,
        "user-key.blake3-derive.distinct-secret.fixed-public-domain-simd4",
        "New protocol: distinct synthetic IKM32||ID32; validated build-time public context constant; four independent users per existing SIMD group"
    ),
    (
        shared_fresh,
        SharedMaster,
        Fresh,
        "user-key.blake3-derive.shared-master.fresh-context",
        "New protocol secondary population: same raw master32, canonical ID32; standard BLAKE3 derive_key including domain hashing per user"
    ),
    (
        shared_call,
        SharedMaster,
        InCall,
        "user-key.blake3-derive.shared-master.domain-in-call",
        "New protocol secondary population: shared master32||ID32; public derive domain prepared once inside call; one-block scalar derivations"
    ),
    (
        shared_call4,
        SharedMaster,
        InCallFour,
        "user-key.blake3-derive.shared-master.domain-in-call-simd4",
        "New protocol secondary population: shared master32||ID32; public domain prepared once inside call; four independent user outputs per SIMD group"
    ),
    (
        shared_static,
        SharedMaster,
        Static,
        "user-key.blake3-derive.shared-master.fixed-public-domain",
        "New protocol secondary population: shared master32||ID32; validated build-time public derive context; scalar user derivations"
    ),
    (
        shared_static4,
        SharedMaster,
        StaticFour,
        "user-key.blake3-derive.shared-master.fixed-public-domain-simd4",
        "New protocol secondary population: shared master32||ID32; validated public derive context constant; four independent user outputs per SIMD group"
    ),
    (
        prf_reference,
        SharedMaster,
        PrfReference,
        "user-key.blake3-keyed-prf.uniform-master.reference",
        "Different uniform32-master PRF protocol: standard keyed BLAKE3(master, domain15||ID32); same-call fresh standard keyed hashing; not a raw-DH extractor"
    ),
    (
        prf_scalar,
        SharedMaster,
        Prf,
        "user-key.blake3-keyed-prf.uniform-master.one-block",
        "Different uniform32-master PRF protocol: exact standard keyed BLAKE3 domain15||ID32 in one short block; no secret-context preparation/cache"
    ),
    (
        prf_four,
        SharedMaster,
        PrfFour,
        "user-key.blake3-keyed-prf.uniform-master.simd4",
        "Different uniform32-master PRF protocol: domain15||ID32, four independent standard keyed BLAKE3 outputs using existing SIMD; no prior secret cache"
    ),
);

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_crypto_bench_api::Pattern;

    #[test]
    fn all_cases_retain_and_check_exact100_full_outputs() {
        for case in cases() {
            for distinct in [false, true] {
                let mut operation = (case.prepare)(&Params {
                    message_len: 32,
                    batch: 100,
                    seed: 1,
                    distinct,
                    pattern: Pattern::Valid,
                })
                .unwrap();
                assert_eq!(operation.operations_per_run(), 100, "{}", case.id);
                assert!(operation.check().is_err());
                for iteration in 0..2 {
                    operation.run(iteration);
                    operation.check().unwrap();
                }
            }
        }
    }

    #[test]
    fn grouped_tails_and_capacity_preserve_actual_user_count() {
        for case in cases() {
            for batch in [1, 3, 4, 7, 99, 100, 128, 500] {
                let mut operation = (case.prepare)(&Params {
                    message_len: 32,
                    batch,
                    seed: 17,
                    distinct: true,
                    pattern: Pattern::Valid,
                })
                .unwrap();
                assert_eq!(operation.operations_per_run(), batch, "{}", case.id);
                operation.run(0);
                operation.check().unwrap();
            }
            assert!(
                (case.prepare)(&Params {
                    message_len: 256,
                    batch: 100,
                    seed: 1,
                    distinct: true,
                    pattern: Pattern::Valid
                })
                .is_err()
            );
        }
    }

    #[test]
    fn fixture_is_the_hkdf619_raw_ikm_and_fixed_id_contract() {
        let params = Params {
            message_len: 32,
            batch: 100,
            seed: 1,
            distinct: true,
            pattern: Pattern::Valid,
        };
        let mut scalar = prepare(&params, Population::DistinctSecret, Mode::Fresh).unwrap();
        let mut packed = prepare(&params, Population::DistinctSecret, Mode::StaticFour).unwrap();
        assert_eq!(scalar.run(0), packed.run(0));
        scalar.check().unwrap();
        packed.check().unwrap();
        let mut id = [0; 32];
        id[..8].copy_from_slice(&1u64.to_be_bytes());
        id[24..].copy_from_slice(&100u64.to_be_bytes());
        let secret = fill((1 ^ 0xc127_893e_568b_23a9u64).wrapping_add(99));
        assert_eq!(
            k::Blake3UserKey::fixed_public_domain().derive(&secret, &id),
            reference(Mode::Fresh, &secret, &id)
        );
    }

    #[test]
    fn second_call_uses_changed_raw_material_and_ids_for_all100_users() {
        let params = Params {
            message_len: 32,
            batch: 100,
            seed: 1,
            distinct: true,
            pattern: Pattern::Valid,
        };
        for (population, mode) in [
            (Population::DistinctSecret, Mode::Fresh),
            (Population::DistinctSecret, Mode::InCall),
            (Population::DistinctSecret, Mode::InCallFour),
            (Population::DistinctSecret, Mode::Static),
            (Population::DistinctSecret, Mode::StaticFour),
            (Population::SharedMaster, Mode::Fresh),
            (Population::SharedMaster, Mode::InCall),
            (Population::SharedMaster, Mode::InCallFour),
            (Population::SharedMaster, Mode::Static),
            (Population::SharedMaster, Mode::StaticFour),
            (Population::SharedMaster, Mode::PrfReference),
            (Population::SharedMaster, Mode::Prf),
            (Population::SharedMaster, Mode::PrfFour),
        ] {
            let mut fixture = prepare_fixture(&params, population, mode).unwrap();
            fixture.run(0);
            fixture.check().unwrap();
            let previous = fixture.outputs.clone();
            // Test-only replacement of raw inputs. No prepared public domain
            // changes and no secret-derived state exists in this fixture.
            for index in 0..100 {
                fixture.secrets[index][31] ^= 0x80;
                fixture.ids[index][15] ^= 1;
                fixture.expected[index] =
                    reference(mode, &fixture.secrets[index], &fixture.ids[index]);
            }
            fixture.run(1);
            fixture.check().unwrap();
            assert_eq!(fixture.outputs.len(), 100);
            for index in 0..100 {
                assert_ne!(fixture.outputs[index], previous[index], "user{index}");
            }
        }
    }
}
