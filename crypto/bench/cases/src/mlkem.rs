//! KEM-only controls. All fixture entropy is public and deterministic; never
//! use these benchmark seed functions to protect a real message or generate keys.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use std::hint::black_box;

fn seed(mut s: u64) -> [u8; 32] {
    let mut out = [0; 32];
    for chunk in out.chunks_exact_mut(8) {
        s = s.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        chunk.copy_from_slice(&(z ^ (z >> 31)).to_le_bytes());
    }
    out
}

macro_rules! profile {
    ($name:ident,$kem:ident) => {
        mod $name {
            use super::*;
            use cdk_rsx_crypto_mlkem::{SharedSecret, $kem as kem};
            #[derive(Clone, Copy)]
            enum Mode {
                Keygen,
                Encapsulate,
                Decapsulate,
            }
            struct Row {
                d: [u8; 32],
                z: [u8; 32],
                m: [u8; 32],
                pair: kem::KeyPair,
                ciphertext: kem::Ciphertext,
                expected: SharedSecret,
            }
            struct Kem {
                rows: Vec<Row>,
                mode: Mode,
                keys: Vec<Option<kem::KeyPair>>,
                encaps: Vec<Option<(kem::Ciphertext, SharedSecret)>>,
                shared: Vec<Option<SharedSecret>>,
                ran: bool,
            }
            fn prepare(p: &Params, mode: Mode) -> Result<Box<dyn Operation>, String> {
                if p.batch == 0 || p.batch > 500 {
                    return Err("ML-KEM batch must be1..=500".into());
                }
                if !matches!(mode, Mode::Decapsulate) && p.pattern != Pattern::Valid {
                    return Err("ML-KEM keygen/encapsulation controls require valid inputs".into());
                }
                let mut rows = Vec::with_capacity(p.batch);
                for i in 0..p.batch {
                    let identity = if p.distinct { i as u64 } else { 0 };
                    let d = seed(p.seed ^ identity.wrapping_mul(3));
                    let z = seed(p.seed ^ identity.wrapping_mul(3) ^ 0x7a7a7a7a7a7a7a7a);
                    let m = seed(p.seed ^ identity.wrapping_mul(3) ^ 0x6d6d6d6d6d6d6d6d);
                    let pair = kem::keygen_from_seeds(&d, &z);
                    let (mut ciphertext, valid_shared) = pair.public.encapsulate_from_seed(&m);
                    let invalid = matches!(p.pattern, Pattern::Invalid)
                        || matches!(p.pattern, Pattern::Mixed) && i % 2 == 1;
                    if invalid {
                        let mut bytes = ciphertext.to_bytes();
                        bytes[0] ^= 1;
                        ciphertext = kem::Ciphertext::from_bytes(&bytes)
                            .map_err(|e| format!("ciphertext: {e:?}"))?;
                    }
                    let expected = pair
                        .secret
                        .decapsulate(&ciphertext)
                        .map_err(|e| format!("fixture: {e:?}"))?;
                    if invalid == (expected.as_bytes() == valid_shared.as_bytes()) {
                        return Err("ML-KEM fixture acceptance mismatch".into());
                    }
                    rows.push(Row {
                        d,
                        z,
                        m,
                        pair,
                        ciphertext,
                        expected,
                    });
                }
                Ok(Box::new(Kem {
                    rows,
                    mode,
                    keys: (0..p.batch).map(|_| None).collect(),
                    encaps: (0..p.batch).map(|_| None).collect(),
                    shared: (0..p.batch).map(|_| None).collect(),
                    ran: false,
                }))
            }
            impl Operation for Kem {
                fn operations_per_run(&self) -> usize {
                    self.rows.len()
                }
                fn run(&mut self, iteration: u64) -> u64 {
                    let mut checksum = iteration;
                    for (i, row) in black_box(&self.rows).iter().enumerate() {
                        let byte = match self.mode {
                            Mode::Keygen => {
                                self.keys[i] = Some(kem::keygen_from_seeds(
                                    black_box(&row.d),
                                    black_box(&row.z),
                                ));
                                black_box(&self.keys[i]);
                                self.keys[i].as_ref().unwrap().public.to_bytes()[0]
                            }
                            Mode::Encapsulate => {
                                self.encaps[i] =
                                    Some(row.pair.public.encapsulate_from_seed(black_box(&row.m)));
                                black_box(&self.encaps[i]);
                                self.encaps[i].as_ref().unwrap().1.as_bytes()[0]
                            }
                            Mode::Decapsulate => {
                                self.shared[i] = Some(
                                    row.pair
                                        .secret
                                        .decapsulate(black_box(&row.ciphertext))
                                        .unwrap(),
                                );
                                black_box(&self.shared[i]);
                                self.shared[i].as_ref().unwrap().as_bytes()[0]
                            }
                        };
                        checksum = checksum.rotate_left(5) ^ u64::from(black_box(byte));
                    }
                    self.ran = true;
                    checksum
                }
                fn check(&mut self) -> Result<(), String> {
                    if !self.ran {
                        return Err("ML-KEM operation has not run".into());
                    }
                    for (i, row) in self.rows.iter().enumerate() {
                        let ok = match self.mode {
                            Mode::Keygen => self.keys[i].as_ref().is_some_and(|k| {
                                k.public.to_bytes() == row.pair.public.to_bytes()
                                    && *k.secret.to_bytes() == *row.pair.secret.to_bytes()
                            }),
                            Mode::Encapsulate => self.encaps[i].as_ref().is_some_and(|(ct, ss)| {
                                ct.to_bytes() == row.ciphertext.to_bytes()
                                    && ss.as_bytes() == row.expected.as_bytes()
                            }),
                            Mode::Decapsulate => self.shared[i]
                                .as_ref()
                                .is_some_and(|ss| ss.as_bytes() == row.expected.as_bytes()),
                        };
                        if !ok {
                            return Err(format!("ML-KEM output mismatch at row{i}"));
                        }
                    }
                    Ok(())
                }
            }
            pub fn keygen(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::Keygen)
            }
            pub fn encapsulate(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::Encapsulate)
            }
            pub fn decapsulate(p: &Params) -> Result<Box<dyn Operation>, String> {
                prepare(p, Mode::Decapsulate)
            }
        }
    };
}
profile!(kem512, mlkem512);
profile!(kem768, mlkem768);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn driver_counts_each_kem_cohort_once_at_every_supported_batch() {
        for factory in [kem512::decapsulate, kem768::decapsulate] {
            for batch in [1, 8, 32, 128, 500] {
                let params = Params {
                    message_len: 32,
                    batch,
                    seed: 7,
                    pattern: Pattern::Mixed,
                    distinct: true,
                };
                let mut operation = factory(&params).unwrap();
                let group = operation.operations_per_run();
                assert_eq!(group, batch);
                assert_eq!(batch % group, 0);
                let mut invocations = 0;
                let mut completed = 0;
                for i in 0..batch / group {
                    black_box(operation.run(i as u64));
                    completed += group;
                    invocations += 1;
                }
                assert_eq!(
                    invocations, 1,
                    "a full KEM cohort must not run per logical record"
                );
                assert_eq!(completed, batch);
                operation.check().unwrap();
            }
        }
    }
}

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "mlkem512.keygen",
            description: "FIPS203512 keygen from64 explicit seed bytes; public deterministic fixture entropy",
            prepare: kem512::keygen,
        },
        Case {
            id: "mlkem512.encapsulate",
            description: "FIPS203512 encapsulation from32 explicit seed bytes; reused validated key",
            prepare: kem512::encapsulate,
        },
        Case {
            id: "mlkem512.decapsulate",
            description: "FIPS203512 decapsulation including implicit rejection; reused validated key",
            prepare: kem512::decapsulate,
        },
        Case {
            id: "mlkem768.keygen",
            description: "FIPS203768 keygen from64 explicit seed bytes; public deterministic fixture entropy",
            prepare: kem768::keygen,
        },
        Case {
            id: "mlkem768.encapsulate",
            description: "FIPS203768 encapsulation from32 explicit seed bytes; reused validated key",
            prepare: kem768::encapsulate,
        },
        Case {
            id: "mlkem768.decapsulate",
            description: "FIPS203768 decapsulation including implicit rejection; reused validated key",
            prepare: kem768::decapsulate,
        },
    ]
}
