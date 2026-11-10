//! Opt-in X25519 fresh-call comparison leaf. Every run computes the full cohort
//! from raw private bytes; no secret object or workspace crosses into the run.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_curves::x25519::{self as x, simd128};
use core::hint::black_box;

#[path = "curves_simd128/hpke.rs"]
mod hpke;

#[derive(Clone, Copy)]
enum Mode {
    Scalar,
    ScalarGlobal,
    SimdFour,
    SimdGlobal,
}

pub fn cases() -> Vec<Case> {
    let mut cases = x25519_cases();
    cases.extend(hpke::cases());
    cases
}

fn x25519_cases() -> Vec<Case> {
    vec![
        Case {
            id: "x25519.dh.independent.fresh-call.simd-control.scalar",
            description: "matched raw-input cohort; imports each local secret during the call, scalar DH and per-output rejection",
            prepare: |p| prepare(p, false, Mode::Scalar),
        },
        Case {
            id: "x25519.dh.independent.fresh-call.simd-control.global-inverse",
            description: "matched raw-input cohort; scalar ladders with global inverse, secret imports and all scratch allocation inside call",
            prepare: |p| prepare(p, false, Mode::ScalarGlobal),
        },
        Case {
            id: "x25519.dh.independent.fresh-call.simd128.per-four-inverse",
            description: "four independent SIMD128 ladders; raw scalar imports and per-four inverse, fixed stack state and no heap workspace",
            prepare: |p| prepare(p, false, Mode::SimdFour),
        },
        Case {
            id: "x25519.dh.independent.fresh-call.simd128.global-inverse",
            description: "four independent SIMD128 ladders; one global field inverse, raw scalar imports and all scratch allocation/drop inside call",
            prepare: |p| prepare(p, false, Mode::SimdGlobal),
        },
        Case {
            id: "x25519.dh.one-local-key.fresh-call.simd-control.scalar",
            description: "matched one-raw-local-secret/many-peer cohort; imports one local secret during call then scalar checked DH for every peer",
            prepare: |p| prepare(p, true, Mode::Scalar),
        },
        Case {
            id: "x25519.dh.one-local-key.fresh-call.simd-control.global-inverse",
            description: "matched one-raw-local-secret/many-peer cohort; scalar ladders/global inverse, key import and scratch allocation/drop inside call",
            prepare: |p| prepare(p, true, Mode::ScalarGlobal),
        },
        Case {
            id: "x25519.dh.one-local-key.fresh-call.simd128.per-four-inverse",
            description: "one raw local secret, SIMD128 groups of four peers; clamping and per-four inverse, fixed stack state and no heap workspace",
            prepare: |p| prepare(p, true, Mode::SimdFour),
        },
        Case {
            id: "x25519.dh.one-local-key.fresh-call.simd128.global-inverse",
            description: "one raw local secret, SIMD128 groups of four peers; clamping, global inverse, all scratch allocation/drop inside call",
            prepare: |p| prepare(p, true, Mode::SimdGlobal),
        },
    ]
}

struct Cohort {
    mode: Mode,
    one_local: bool,
    local: [u8; 32],
    private: Vec<[u8; 32]>,
    peers: Vec<[u8; 32]>,
    expected: Vec<Option<[u8; 32]>>,
    output: Vec<[u8; 32]>,
    valid: Vec<bool>,
    ran: bool,
}

fn seed(p: &Params, i: usize, domain: u8) -> [u8; 32] {
    // Match the existing scalar/final-inverse fresh-call corpus exactly.
    let mut input = [0u8; 17];
    input[..8].copy_from_slice(&p.seed.to_le_bytes());
    input[8..16].copy_from_slice(&(if p.distinct { i } else { 0 } as u64).to_le_bytes());
    input[16] = domain;
    cdk_rsx_crypto_hash::sha256(&input)
}

fn prepare(p: &Params, one_local: bool, mode: Mode) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0 || p.batch > 1024 {
        return Err("X25519 SIMD fixture requires batch1..1024".into());
    }
    let local = seed(p, 0, 1);
    let private: Vec<_> = if one_local {
        Vec::new()
    } else {
        (0..p.batch).map(|i| seed(p, i, 1)).collect()
    };
    let peers: Vec<_> = (0..p.batch)
        .map(|i| {
            let invalid = match p.pattern {
                Pattern::Valid => false,
                Pattern::Invalid => true,
                Pattern::Mixed => i % 2 == 1,
            };
            if invalid {
                [0u8; 32]
            } else {
                *x::SecretKey::from_bytes(seed(p, i, 2))
                    .public_key()
                    .as_bytes()
            }
        })
        .collect();
    let expected = peers
        .iter()
        .enumerate()
        .map(|(i, peer)| {
            x::SecretKey::from_bytes(if one_local { local } else { private[i] })
                .agree(&x::PublicKey::from_bytes(*peer))
                .ok()
                .map(|shared| *shared.as_bytes())
        })
        .collect();
    Ok(Box::new(Cohort {
        mode,
        one_local,
        local,
        private,
        peers,
        expected,
        output: vec![[0u8; 32]; p.batch],
        valid: vec![false; p.batch],
        ran: false,
    }))
}

fn retain(result: Result<x::SharedSecret, x::Error>, bytes: &mut [u8; 32], valid: &mut bool) {
    *valid = result.is_ok();
    *bytes = result.map(|shared| *shared.as_bytes()).unwrap_or([0; 32]);
}

impl Operation for Cohort {
    fn operations_per_run(&self) -> usize {
        self.peers.len()
    }

    fn run(&mut self, _: u64) -> u64 {
        match self.mode {
            Mode::Scalar => {
                if self.one_local {
                    let secret = x::SecretKey::from_bytes(black_box(self.local));
                    for i in 0..self.peers.len() {
                        let peer = x::PublicKey::from_bytes(black_box(self.peers[i]));
                        retain(secret.agree(&peer), &mut self.output[i], &mut self.valid[i]);
                    }
                } else {
                    for i in 0..self.peers.len() {
                        let secret = x::SecretKey::from_bytes(black_box(self.private[i]));
                        let peer = x::PublicKey::from_bytes(black_box(self.peers[i]));
                        retain(secret.agree(&peer), &mut self.output[i], &mut self.valid[i]);
                    }
                }
            }
            Mode::ScalarGlobal => {
                let mut scratch: Vec<_> = (0..self.peers.len())
                    .map(|_| x::BatchScratch::default())
                    .collect();
                if self.one_local {
                    let secret = x::SecretKey::from_bytes(black_box(self.local));
                    secret
                        .agree_batch_experimental(
                            black_box(&self.peers),
                            black_box(&mut self.output),
                            black_box(&mut self.valid),
                            &mut scratch,
                        )
                        .unwrap();
                } else {
                    let secrets: Vec<_> = black_box(&self.private)
                        .iter()
                        .map(|raw| x::SecretKey::from_bytes(*raw))
                        .collect();
                    x::agree_batch_independent_experimental(
                        secrets
                            .iter()
                            .zip(black_box(&self.peers))
                            .map(|(key, bytes)| (key, x::PublicKey::from_bytes(*bytes))),
                        &mut scratch,
                        |i, result| retain(result, &mut self.output[i], &mut self.valid[i]),
                    )
                    .unwrap();
                }
            }
            Mode::SimdFour | Mode::SimdGlobal => {
                let mode = match self.mode {
                    Mode::SimdFour => simd128::Inversion::PerFour,
                    _ => simd128::Inversion::Global,
                };
                let mut scratch: Vec<_> = (0..simd128::scratch_len(self.peers.len(), mode))
                    .map(|_| simd128::Scratch::default())
                    .collect();
                if self.one_local {
                    simd128::agree_one_local(
                        black_box(&self.local),
                        black_box(&self.peers),
                        black_box(&mut self.output),
                        black_box(&mut self.valid),
                        &mut scratch,
                        mode,
                    )
                    .unwrap();
                } else {
                    simd128::agree_independent(
                        black_box(&self.private),
                        black_box(&self.peers),
                        black_box(&mut self.output),
                        black_box(&mut self.valid),
                        &mut scratch,
                        mode,
                    )
                    .unwrap();
                }
                // Drop and clear the temporary allocation inside the timed run.
                drop(scratch);
            }
        }
        self.ran = true;
        black_box(&self.output);
        black_box(&self.valid);
        self.output
            .iter()
            .zip(&self.valid)
            .fold(0u64, |a, (bytes, good)| {
                bytes
                    .iter()
                    .fold(a.rotate_left(7) ^ u64::from(*good), |b, x| {
                        b.rotate_left(5) ^ u64::from(*x)
                    })
            })
    }

    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("X25519 cohort was never executed".into());
        }
        for i in 0..self.peers.len() {
            if self.valid[i] != self.expected[i].is_some()
                || self.output[i] != self.expected[i].unwrap_or([0; 32])
            {
                return Err(format!("X25519 fresh SIMD/control mismatch at record {i}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composition_cases_append_without_changing_x25519_control_groups() {
        let all = cases();
        assert_eq!(x25519_cases().len(), 8);
        assert_eq!(all.len(), 14);
        for (i, case) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|prior| prior.id != case.id));
        }
    }

    #[test]
    fn every_record_matches_in_all_real_cohorts_and_patterns() {
        for batch in [1, 8, 32, 100, 128, 500] {
            for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                for distinct in [false, true] {
                    let p = Params {
                        message_len: 32,
                        batch,
                        seed: 91,
                        pattern,
                        distinct,
                    };
                    for topology in x25519_cases().chunks_exact(4) {
                        let mut expected = None;
                        for case in topology {
                            let mut op = (case.prepare)(&p).unwrap();
                            assert_eq!(op.operations_per_run(), batch);
                            assert!(op.check().is_err());
                            let checksum = op.run(0);
                            op.check().unwrap();
                            match expected {
                                Some(value) => assert_eq!(checksum, value, "{}", case.id),
                                None => expected = Some(checksum),
                            }
                            assert_eq!(checksum, op.run(1));
                            op.check().unwrap();
                        }
                    }
                }
            }
        }
    }
}
