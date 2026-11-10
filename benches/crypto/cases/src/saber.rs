//! Full fixed-format Round3 KEM operations; exact cohorts and complete outputs.
//! Independent official KATs run at setup on the selected backend before timing.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_saber::{self as s, Backend};
use std::hint::black_box;
#[derive(Clone, Copy)]
enum Algorithm {
    Light,
    Saber,
}
#[derive(Clone, Copy)]
enum Kind {
    Keygen,
    Encapsulate,
    Decapsulate,
    Polynomial,
}
struct Item {
    seeds: [[u8; 32]; 4],
    pk: Vec<u8>,
    sk: Vec<u8>,
    ct: Vec<u8>,
    expected_ss: [u8; 32],
    output_pk: Vec<u8>,
    output_sk: Vec<u8>,
    output_ct: Vec<u8>,
    output_ss: [u8; 32],
    poly: Option<Box<PolyItem>>,
}
struct PolyItem {
    a: s::polynomial::Polynomial,
    b: s::polynomial::Polynomial,
    expected: s::polynomial::Polynomial,
    output: s::polynomial::Polynomial,
}
struct Fixture {
    algorithm: Algorithm,
    kind: Kind,
    backend: Backend,
    items: Vec<Item>,
    ran: bool,
}
fn bytes(mut x: u64, n: usize) -> Vec<u8> {
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}
fn known_answer(algorithm: Algorithm, backend: Backend) -> Result<(), String> {
    let entropy = include_bytes!("../../../../cdk-rsx/ver1/crates/crypto/saber/tests/vectors/kat0-entropy.bin");
    macro_rules! check {
        ($module:ident,$prefix:literal) => {{
            let pair = s::$module::keygen_from_seeds(
                entropy[..32].try_into().unwrap(),
                entropy[32..64].try_into().unwrap(),
                entropy[64..96].try_into().unwrap(),
                backend,
            );
            let reference = s::$module::keygen_from_seeds(
                entropy[..32].try_into().unwrap(),
                entropy[32..64].try_into().unwrap(),
                entropy[64..96].try_into().unwrap(),
                Backend::ScalarSchoolbook,
            );
            let (expected_ct, expected_ss) = reference.public.encapsulate_from_seed(
                entropy[96..].try_into().unwrap(),
                Backend::ScalarSchoolbook,
            );
            let (ct, ss) = pair
                .public
                .encapsulate_from_seed(entropy[96..].try_into().unwrap(), backend);
            if pair.public.as_bytes() != reference.public.as_bytes()
                || pair.secret.as_bytes() != reference.secret.as_bytes()
                || ct.as_bytes() != expected_ct.as_bytes()
                || ss.as_bytes() != expected_ss.as_bytes()
                || pair.secret.decapsulate(&ct, backend).as_bytes() != ss.as_bytes()
            {
                return Err(format!(
                    "C/KAT-validated scalar setup oracle differs for {} {backend:?}",
                    $prefix
                ));
            }
            let mut bad = *ct.as_bytes();
            bad[0] ^= 1;
            let bad = s::$module::Ciphertext::from_bytes(&bad).unwrap();
            if pair.secret.decapsulate(&bad, backend).as_bytes()
                != reference
                    .secret
                    .decapsulate(&bad, Backend::ScalarSchoolbook)
                    .as_bytes()
            {
                return Err(format!(
                    "official C implicit rejection differs for {} {backend:?}",
                    $prefix
                ));
            }
        }};
    }
    match algorithm {
        Algorithm::Light => check!(lightsaber, "lightsaber"),
        Algorithm::Saber => check!(saber, "saber"),
    };
    Ok(())
}
fn prepare(
    p: &Params,
    algorithm: Algorithm,
    kind: Kind,
    backend: Backend,
) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0 || p.batch > 500 {
        return Err("SABER cohort must contain 1..=500 actual operations".into());
    }
    if !p.distinct {
        return Err("fresh SABER cases require distinct=true; no prior-key cache".into());
    }
    let size = if matches!(kind, Kind::Polynomial) {
        512
    } else {
        32
    };
    if p.message_len != size {
        return Err(format!(
            "fixed-format SABER case requires size {size}: 32-byte entropy or 256 u16 coefficients"
        ));
    }
    known_answer(algorithm, backend)?;
    let mut items = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let seed = p.seed.wrapping_add(i as u64);
        let material = bytes(seed ^ 0x498e773b1, 128);
        let seeds =
            core::array::from_fn(|j| material[j * 32..j * 32 + 32].try_into().expect("seed"));
        let mut item = Item {
            seeds,
            pk: Vec::new(),
            sk: Vec::new(),
            ct: Vec::new(),
            expected_ss: [0; 32],
            output_pk: Vec::new(),
            output_sk: Vec::new(),
            output_ct: Vec::new(),
            output_ss: [0; 32],
            poly: None,
        };
        if matches!(kind, Kind::Polynomial) {
            let mut poly = Box::new(PolyItem {
                a: [0; 256],
                b: [0; 256],
                expected: [0; 256],
                output: [0; 256],
            });
            let input = bytes(seed ^ 0x3f719a, 1024);
            for j in 0..256 {
                poly.a[j] = u16::from_le_bytes(input[j * 2..j * 2 + 2].try_into().unwrap());
                poly.b[j] =
                    u16::from_le_bytes(input[512 + j * 2..512 + j * 2 + 2].try_into().unwrap());
            }
            poly.expected = s::polynomial::multiply(&poly.a, &poly.b, Backend::ScalarSchoolbook);
            item.poly = Some(poly);
        } else {
            macro_rules! stage {
                ($module:ident) => {{
                    let pair = s::$module::keygen_from_seeds(
                        &item.seeds[0],
                        &item.seeds[1],
                        &item.seeds[2],
                        Backend::ScalarSchoolbook,
                    );
                    let (ct, ss) = pair
                        .public
                        .encapsulate_from_seed(&item.seeds[3], Backend::ScalarSchoolbook);
                    item.pk = pair.public.as_bytes().to_vec();
                    item.sk = pair.secret.as_bytes().to_vec();
                    item.ct = ct.as_bytes().to_vec();
                    item.expected_ss = *ss.as_bytes();
                    let valid = match p.pattern {
                        Pattern::Valid => true,
                        Pattern::Invalid => false,
                        Pattern::Mixed => i % 2 == 0,
                    };
                    if matches!(kind, Kind::Decapsulate) && !valid {
                        let pos = i % item.ct.len();
                        item.ct[pos] ^= 1 << (i % 8);
                        let ct = s::$module::Ciphertext::from_bytes(&item.ct).unwrap();
                        item.expected_ss = *pair
                            .secret
                            .decapsulate(&ct, Backend::ScalarSchoolbook)
                            .as_bytes();
                    }
                    if matches!(kind, Kind::Keygen) {
                        item.output_pk = vec![0; s::$module::PUBLIC_KEY_BYTES];
                        item.output_sk = vec![0; s::$module::SECRET_KEY_BYTES];
                    }
                    if matches!(kind, Kind::Encapsulate) {
                        item.output_ct = vec![0; s::$module::CIPHERTEXT_BYTES];
                    }
                }};
            }
            match algorithm {
                Algorithm::Light => stage!(lightsaber),
                Algorithm::Saber => stage!(saber),
            };
        }
        items.push(item);
    }
    Ok(Box::new(Fixture {
        algorithm,
        kind,
        backend,
        items,
        ran: false,
    }))
}
impl Operation for Fixture {
    fn operations_per_run(&self) -> usize {
        self.items.len()
    }
    fn run(&mut self, _iteration: u64) -> u64 {
        let mut checksum = 0u64;
        for item in &mut self.items {
            let backend = black_box(self.backend);
            if matches!(self.kind, Kind::Polynomial) {
                let poly = item.poly.as_mut().expect("polynomial fixture");
                poly.output =
                    s::polynomial::multiply(black_box(&poly.a), black_box(&poly.b), backend);
            } else {
                macro_rules! perform {
                    ($module:ident) => {{
                        match self.kind {
                            Kind::Keygen => {
                                let seeds = black_box(&item.seeds);
                                let pair = s::$module::keygen_from_seeds(
                                    &seeds[0], &seeds[1], &seeds[2], backend,
                                );
                                item.output_pk
                                    .copy_from_slice(black_box(pair.public.as_bytes()));
                                item.output_sk
                                    .copy_from_slice(black_box(pair.secret.as_bytes()));
                            }
                            Kind::Encapsulate => {
                                let key =
                                    s::$module::EncapsulationKey::from_bytes(black_box(&item.pk))
                                        .expect("fixed format");
                                let (ct, ss) =
                                    key.encapsulate_from_seed(black_box(&item.seeds[3]), backend);
                                item.output_ct.copy_from_slice(black_box(ct.as_bytes()));
                                item.output_ss = *black_box(ss.as_bytes());
                            }
                            Kind::Decapsulate => {
                                let key =
                                    s::$module::DecapsulationKey::from_bytes(black_box(&item.sk))
                                        .expect("fixed format");
                                let ct = s::$module::Ciphertext::from_bytes(black_box(&item.ct))
                                    .expect("fixed format");
                                item.output_ss =
                                    *black_box(key.decapsulate(&ct, backend).as_bytes());
                            }
                            Kind::Polynomial => unreachable!(),
                        }
                    }};
                }
                match self.algorithm {
                    Algorithm::Light => perform!(lightsaber),
                    Algorithm::Saber => perform!(saber),
                };
            }
            black_box(item.output_pk.as_slice());
            black_box(item.output_sk.as_slice());
            black_box(item.output_ct.as_slice());
            black_box(item.output_ss);
            checksum = checksum.rotate_left(7)
                ^ u64::from_le_bytes(item.output_ss[..8].try_into().unwrap());
            if let Some(poly) = &item.poly {
                black_box(poly.output.as_slice());
                checksum ^= poly.output[0] as u64;
            }
            for output in [&item.output_pk, &item.output_sk, &item.output_ct] {
                if let Some(b) = output.first() {
                    checksum ^= *b as u64;
                }
            }
        }
        self.ran = true;
        checksum
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("SABER fixture has not run".into());
        }
        for (i, item) in self.items.iter().enumerate() {
            let valid = match self.kind {
                Kind::Keygen => item.output_pk == item.pk && item.output_sk == item.sk,
                Kind::Encapsulate => {
                    item.output_ct == item.ct && item.output_ss == item.expected_ss
                }
                Kind::Decapsulate => item.output_ss == item.expected_ss,
                Kind::Polynomial => {
                    let poly = item.poly.as_ref().expect("polynomial fixture");
                    poly.output == poly.expected
                }
            };
            if !valid {
                return Err(format!("full SABER output differs at logical operation{i}"));
            }
        }
        Ok(())
    }
}
pub(crate) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "lightsaber-keygen-scalar-schoolbook-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, keygen with fresh in-call context; scalar-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| prepare(p, Algorithm::Light, Kind::Keygen, Backend::ScalarSchoolbook),
        },
        Case {
            id: "lightsaber-keygen-simd-schoolbook-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, keygen with fresh in-call context; simd-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| prepare(p, Algorithm::Light, Kind::Keygen, Backend::SimdSchoolbook),
        },
        Case {
            id: "lightsaber-keygen-simd-karatsuba-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, keygen with fresh in-call context; simd-karatsuba; exact outputs and implicit rejection checked",
            prepare: |p| prepare(p, Algorithm::Light, Kind::Keygen, Backend::SimdKaratsuba),
        },
        Case {
            id: "lightsaber-keygen-simd-toom4-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, keygen with fresh in-call context; simd-toom4; exact outputs and implicit rejection checked",
            prepare: |p| prepare(p, Algorithm::Light, Kind::Keygen, Backend::SimdToomCook4),
        },
        Case {
            id: "lightsaber-encapsulate-scalar-schoolbook-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, encapsulate with fresh in-call context; scalar-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Light,
                    Kind::Encapsulate,
                    Backend::ScalarSchoolbook,
                )
            },
        },
        Case {
            id: "lightsaber-encapsulate-simd-schoolbook-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, encapsulate with fresh in-call context; simd-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Light,
                    Kind::Encapsulate,
                    Backend::SimdSchoolbook,
                )
            },
        },
        Case {
            id: "lightsaber-encapsulate-simd-karatsuba-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, encapsulate with fresh in-call context; simd-karatsuba; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Light,
                    Kind::Encapsulate,
                    Backend::SimdKaratsuba,
                )
            },
        },
        Case {
            id: "lightsaber-encapsulate-simd-toom4-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, encapsulate with fresh in-call context; simd-toom4; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Light,
                    Kind::Encapsulate,
                    Backend::SimdToomCook4,
                )
            },
        },
        Case {
            id: "lightsaber-decapsulate-scalar-schoolbook-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, decapsulate with fresh in-call context; scalar-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Light,
                    Kind::Decapsulate,
                    Backend::ScalarSchoolbook,
                )
            },
        },
        Case {
            id: "lightsaber-decapsulate-simd-schoolbook-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, decapsulate with fresh in-call context; simd-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Light,
                    Kind::Decapsulate,
                    Backend::SimdSchoolbook,
                )
            },
        },
        Case {
            id: "lightsaber-decapsulate-simd-karatsuba-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, decapsulate with fresh in-call context; simd-karatsuba; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Light,
                    Kind::Decapsulate,
                    Backend::SimdKaratsuba,
                )
            },
        },
        Case {
            id: "lightsaber-decapsulate-simd-toom4-fresh",
            description: "Round3 lightsaber fixed 32-byte entropy, decapsulate with fresh in-call context; simd-toom4; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Light,
                    Kind::Decapsulate,
                    Backend::SimdToomCook4,
                )
            },
        },
        Case {
            id: "saber-keygen-scalar-schoolbook-fresh",
            description: "Round3 saber fixed 32-byte entropy, keygen with fresh in-call context; scalar-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| prepare(p, Algorithm::Saber, Kind::Keygen, Backend::ScalarSchoolbook),
        },
        Case {
            id: "saber-keygen-simd-schoolbook-fresh",
            description: "Round3 saber fixed 32-byte entropy, keygen with fresh in-call context; simd-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| prepare(p, Algorithm::Saber, Kind::Keygen, Backend::SimdSchoolbook),
        },
        Case {
            id: "saber-keygen-simd-karatsuba-fresh",
            description: "Round3 saber fixed 32-byte entropy, keygen with fresh in-call context; simd-karatsuba; exact outputs and implicit rejection checked",
            prepare: |p| prepare(p, Algorithm::Saber, Kind::Keygen, Backend::SimdKaratsuba),
        },
        Case {
            id: "saber-keygen-simd-toom4-fresh",
            description: "Round3 saber fixed 32-byte entropy, keygen with fresh in-call context; simd-toom4; exact outputs and implicit rejection checked",
            prepare: |p| prepare(p, Algorithm::Saber, Kind::Keygen, Backend::SimdToomCook4),
        },
        Case {
            id: "saber-encapsulate-scalar-schoolbook-fresh",
            description: "Round3 saber fixed 32-byte entropy, encapsulate with fresh in-call context; scalar-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Encapsulate,
                    Backend::ScalarSchoolbook,
                )
            },
        },
        Case {
            id: "saber-encapsulate-simd-schoolbook-fresh",
            description: "Round3 saber fixed 32-byte entropy, encapsulate with fresh in-call context; simd-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Encapsulate,
                    Backend::SimdSchoolbook,
                )
            },
        },
        Case {
            id: "saber-encapsulate-simd-karatsuba-fresh",
            description: "Round3 saber fixed 32-byte entropy, encapsulate with fresh in-call context; simd-karatsuba; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Encapsulate,
                    Backend::SimdKaratsuba,
                )
            },
        },
        Case {
            id: "saber-encapsulate-simd-toom4-fresh",
            description: "Round3 saber fixed 32-byte entropy, encapsulate with fresh in-call context; simd-toom4; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Encapsulate,
                    Backend::SimdToomCook4,
                )
            },
        },
        Case {
            id: "saber-decapsulate-scalar-schoolbook-fresh",
            description: "Round3 saber fixed 32-byte entropy, decapsulate with fresh in-call context; scalar-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Decapsulate,
                    Backend::ScalarSchoolbook,
                )
            },
        },
        Case {
            id: "saber-decapsulate-simd-schoolbook-fresh",
            description: "Round3 saber fixed 32-byte entropy, decapsulate with fresh in-call context; simd-schoolbook; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Decapsulate,
                    Backend::SimdSchoolbook,
                )
            },
        },
        Case {
            id: "saber-decapsulate-simd-karatsuba-fresh",
            description: "Round3 saber fixed 32-byte entropy, decapsulate with fresh in-call context; simd-karatsuba; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Decapsulate,
                    Backend::SimdKaratsuba,
                )
            },
        },
        Case {
            id: "saber-decapsulate-simd-toom4-fresh",
            description: "Round3 saber fixed 32-byte entropy, decapsulate with fresh in-call context; simd-toom4; exact outputs and implicit rejection checked",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Decapsulate,
                    Backend::SimdToomCook4,
                )
            },
        },
        Case {
            id: "saber-polynomial-scalar-schoolbook",
            description: "Full 256-coefficient negacyclic polynomial product modulo8192; fixed512-byte operand; scalar-schoolbook",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Polynomial,
                    Backend::ScalarSchoolbook,
                )
            },
        },
        Case {
            id: "saber-polynomial-simd-schoolbook",
            description: "Full 256-coefficient negacyclic polynomial product modulo8192; fixed512-byte operand; simd-schoolbook",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Polynomial,
                    Backend::SimdSchoolbook,
                )
            },
        },
        Case {
            id: "saber-polynomial-simd-karatsuba",
            description: "Full 256-coefficient negacyclic polynomial product modulo8192; fixed512-byte operand; simd-karatsuba",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Polynomial,
                    Backend::SimdKaratsuba,
                )
            },
        },
        Case {
            id: "saber-polynomial-simd-toom4",
            description: "Full 256-coefficient negacyclic polynomial product modulo8192; fixed512-byte operand; simd-toom4",
            prepare: |p| {
                prepare(
                    p,
                    Algorithm::Saber,
                    Kind::Polynomial,
                    Backend::SimdToomCook4,
                )
            },
        },
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact100_all_kem_outputs_valid_invalid_mixed_and_repeat() {
        for case in cases() {
            let polynomial = case.id.starts_with("saber-polynomial-");
            for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                let p = Params {
                    batch: 100,
                    message_len: if polynomial { 512 } else { 32 },
                    distinct: true,
                    seed: 73,
                    pattern,
                };
                let mut operation = (case.prepare)(&p).unwrap();
                assert_eq!(operation.operations_per_run(), 100);
                for iteration in [0, 1] {
                    black_box(operation.run(iteration));
                    operation.check().unwrap();
                }
            }
        }
    }
    #[test]
    fn actual_capacity_groups_and_fresh_population_admission() {
        for case in cases().into_iter().filter(|c| c.id.contains("simd-toom4")) {
            for batch in [1, 8, 32, 128, 500] {
                let p = Params {
                    batch,
                    message_len: if case.id.starts_with("saber-polynomial-") {
                        512
                    } else {
                        32
                    },
                    distinct: true,
                    seed: 91,
                    pattern: Pattern::Mixed,
                };
                let mut op = (case.prepare)(&p).unwrap();
                assert_eq!(op.operations_per_run(), batch);
                op.run(0);
                op.check().unwrap();
            }
            for batch in [0, 501] {
                assert!(
                    (case.prepare)(&Params {
                        batch,
                        message_len: 32,
                        distinct: true,
                        seed: 1,
                        pattern: Pattern::Valid
                    })
                    .is_err()
                );
            }
        }
    }
}
