//! Research-only FourQ controls. Public deterministic fixture secrets are never
//! suitable for live ECDH. Message length does not apply to these fixed32-byte APIs.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_fourq::{Error, PublicKey, SecretKey, SharedSecret};
use std::hint::black_box;

#[derive(Clone, Copy)]
enum Mode {
    Public,
    Agree,
    Validate,
}
struct Row {
    secret: SecretKey,
    peer: [u8; 32],
    public: PublicKey,
    expected: Option<[u8; 32]>,
    valid: bool,
}
struct FourQ {
    rows: Vec<Row>,
    mode: Mode,
    public: Vec<Option<Result<PublicKey, Error>>>,
    shared: Vec<Option<Result<SharedSecret, Error>>>,
    valid: Vec<bool>,
    ran: bool,
}
fn prepare(p: &Params, mode: Mode) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0 || p.batch > 500 {
        return Err("FourQ batch must be1..=500".into());
    }
    if matches!(mode, Mode::Public) && p.pattern != Pattern::Valid {
        return Err("FourQ public-key control requires valid scalar inputs".into());
    }
    let mut rows = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let identity = if p.distinct { i as u64 } else { 0 };
        let mut a = [0u8; 32];
        let mut b = [0u8; 32];
        for j in 0..4 {
            let x = p
                .seed
                .wrapping_add(identity.wrapping_mul(17))
                .wrapping_add(j as u64);
            a[j * 8..j * 8 + 8].copy_from_slice(
                &x.wrapping_mul(0x9e3779b97f4a7c15)
                    .wrapping_add(1)
                    .to_le_bytes(),
            );
            b[j * 8..j * 8 + 8].copy_from_slice(
                &x.wrapping_mul(0xbf58476d1ce4e5b9)
                    .wrapping_add(3)
                    .to_le_bytes(),
            );
        }
        let secret = SecretKey::from_bytes(a).map_err(|e| format!("FourQ fixture: {e:?}"))?;
        let other = SecretKey::from_bytes(b).map_err(|e| format!("FourQ fixture: {e:?}"))?;
        let public = secret
            .public_key()
            .map_err(|e| format!("FourQ fixture: {e:?}"))?;
        let other_public = other
            .public_key()
            .map_err(|e| format!("FourQ fixture: {e:?}"))?;
        let valid = match p.pattern {
            Pattern::Valid => true,
            Pattern::Invalid => false,
            Pattern::Mixed => i % 2 == 0,
        };
        let mut peer = *other_public.as_bytes();
        if !valid {
            peer[15] |= 128;
        } // forbidden encoding bit, outside all valid points
        let expected = if valid {
            let ss = secret
                .agree(&other_public)
                .map_err(|e| format!("FourQ fixture: {e:?}"))?;
            let control = other
                .agree(&public)
                .map_err(|e| format!("FourQ fixture: {e:?}"))?;
            if ss.as_bytes() != control.as_bytes() {
                return Err("FourQ ECDH symmetry mismatch".into());
            }
            Some(*ss.as_bytes())
        } else {
            None
        };
        rows.push(Row {
            secret,
            peer,
            public,
            expected,
            valid,
        });
    }
    Ok(Box::new(FourQ {
        rows,
        mode,
        public: (0..p.batch).map(|_| None).collect(),
        shared: (0..p.batch).map(|_| None).collect(),
        valid: vec![false; p.batch],
        ran: false,
    }))
}
impl Operation for FourQ {
    fn operations_per_run(&self) -> usize {
        self.rows.len()
    }
    fn run(&mut self, iteration: u64) -> u64 {
        let mut checksum = iteration;
        for (i, row) in black_box(&self.rows).iter().enumerate() {
            let byte = match self.mode {
                Mode::Public => {
                    self.public[i] = Some(row.secret.public_key());
                    black_box(&self.public[i]);
                    self.public[i]
                        .as_ref()
                        .unwrap()
                        .as_ref()
                        .map(|p| p.as_bytes()[0])
                        .unwrap_or(0)
                }
                Mode::Agree => {
                    self.shared[i] = Some(
                        PublicKey::from_bytes(*black_box(&row.peer))
                            .and_then(|peer| row.secret.agree(&peer)),
                    );
                    black_box(&self.shared[i]);
                    self.shared[i]
                        .as_ref()
                        .unwrap()
                        .as_ref()
                        .map(|s| s.as_bytes()[0])
                        .unwrap_or(0)
                }
                Mode::Validate => {
                    let public = PublicKey::from_bytes(*black_box(&row.peer));
                    self.valid[i] = black_box(&public).is_ok();
                    self.public[i] = Some(public);
                    self.valid[i] as u8
                }
            };
            checksum = checksum.rotate_left(5) ^ u64::from(black_box(byte));
        }
        self.ran = true;
        checksum
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("FourQ operation has not run".into());
        }
        for (i, row) in self.rows.iter().enumerate() {
            let ok = match self.mode {
                Mode::Public => self.public[i]
                    .as_ref()
                    .is_some_and(|p| p.as_ref() == Ok(&row.public)),
                Mode::Validate => self.valid[i] == row.valid,
                Mode::Agree => match (&self.shared[i], row.expected) {
                    (Some(Ok(ss)), Some(expected)) => ss.as_bytes() == &expected,
                    (Some(Err(_)), None) => true,
                    _ => false,
                },
            };
            if !ok {
                return Err(format!("FourQ output mismatch at row{i}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn driver_counts_the_fourq_cohort_once_at_every_supported_batch() {
        for batch in [1, 8, 32, 128, 500] {
            let params = Params {
                message_len: 32,
                batch,
                seed: 7,
                pattern: Pattern::Mixed,
                distinct: true,
            };
            let mut operation = agree(&params).unwrap();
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
                "a full FourQ cohort must not run per logical record"
            );
            assert_eq!(completed, batch);
            operation.check().unwrap();
        }
    }
}
fn public(p: &Params) -> Result<Box<dyn Operation>, String> {
    prepare(p, Mode::Public)
}
fn agree(p: &Params) -> Result<Box<dyn Operation>, String> {
    prepare(p, Mode::Agree)
}
fn validate(p: &Params) -> Result<Box<dyn Operation>, String> {
    prepare(p, Mode::Validate)
}
pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "fourq.research.public",
            description: "Research-only portable64 FourQ public-key derivation; fixed32-byte entropy",
            prepare: public,
        },
        Case {
            id: "fourq.research.agree",
            description: "Research-only checked compressed peer decode+cofactor ECDH; malformed encodings reject early",
            prepare: agree,
        },
        Case {
            id: "fourq.research.validate",
            description: "Research-only canonical compressed FourQ point validation",
            prepare: validate,
        },
    ]
}
