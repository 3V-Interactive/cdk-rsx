//! Independent local keys and peer coordinates. Key import and any batch
//! workspace allocation are measured; no prepared key crosses into run.
use super::*;

pub(super) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "x25519.keygen.independent.fresh-call.scalar-cohort",
            description: "independent public derivations; raw-secret import inside call",
            prepare: |p| prepare(p, true, false),
        },
        Case {
            id: "x25519.keygen.independent.fresh-call.batch-experimental",
            description: "independent public derivations; final map inversion shared, secret/scratch allocation inside call",
            prepare: |p| prepare(p, true, true),
        },
        Case {
            id: "x25519.dh.independent.fresh-call.scalar-cohort",
            description: "independent secret/peer pairs; raw-secret import inside call, per-record rejection",
            prepare: |p| prepare(p, false, false),
        },
        Case {
            id: "x25519.dh.independent.fresh-call.batch-experimental",
            description: "independent secret/peer pairs; final inversion shared, secret/scratch allocation inside call",
            prepare: |p| prepare(p, false, true),
        },
    ]
}

struct Cohort {
    keygen: bool,
    batch: bool,
    raw: Vec<[u8; 32]>,
    peers: Vec<x::PublicKey>,
    expected: Vec<Option<[u8; 32]>>,
    outputs: Vec<[u8; 32]>,
    valid: Vec<bool>,
}

fn prepare(p: &Params, keygen: bool, batch: bool) -> Result<Box<dyn Operation>, String> {
    check_params(p)?;
    let raw: Vec<_> = (0..p.batch).map(|i| seed(p, i, 1)).collect();
    let peers: Vec<_> = (0..p.batch)
        .map(|i| {
            if invalid(p.pattern, i) {
                x::PublicKey::from_bytes([0; 32])
            } else {
                x::SecretKey::from_bytes(seed(p, i, 2)).public_key()
            }
        })
        .collect();
    let expected = raw
        .iter()
        .zip(&peers)
        .map(|(secret, peer)| {
            let secret = x::SecretKey::from_bytes(*secret);
            if keygen {
                Some(*secret.public_key().as_bytes())
            } else {
                secret.agree(peer).ok().map(|shared| *shared.as_bytes())
            }
        })
        .collect();
    Ok(Box::new(Cohort {
        keygen,
        batch,
        raw,
        peers,
        expected,
        outputs: vec![[0; 32]; p.batch],
        valid: vec![false; p.batch],
    }))
}

impl Operation for Cohort {
    fn operations_per_run(&self) -> usize {
        self.raw.len()
    }
    fn run(&mut self, _: u64) -> u64 {
        if self.batch {
            let secrets: Vec<_> = black_box(&self.raw)
                .iter()
                .map(|raw| x::SecretKey::from_bytes(*raw))
                .collect();
            let mut scratch: Vec<_> = (0..self.raw.len())
                .map(|_| x::BatchScratch::default())
                .collect();
            if self.keygen {
                x::public_keys_batch_experimental(
                    secrets.iter(),
                    black_box(&mut self.outputs),
                    &mut scratch,
                )
                .unwrap();
                self.valid.fill(true);
            } else {
                x::agree_batch_independent_experimental(
                    secrets
                        .iter()
                        .zip(black_box(&self.peers))
                        .map(|(secret, public)| (secret, *public)),
                    &mut scratch,
                    |i, result| {
                        self.valid[i] = result.is_ok();
                        self.outputs[i] =
                            result.map(|shared| *shared.as_bytes()).unwrap_or([0; 32]);
                    },
                )
                .unwrap();
            }
        } else {
            for i in 0..self.raw.len() {
                let secret = x::SecretKey::from_bytes(black_box(self.raw[i]));
                if self.keygen {
                    self.outputs[i] = *secret.public_key().as_bytes();
                    self.valid[i] = true;
                } else {
                    let result = secret.agree(black_box(&self.peers[i]));
                    self.valid[i] = result.is_ok();
                    self.outputs[i] = result.map(|shared| *shared.as_bytes()).unwrap_or([0; 32]);
                }
            }
        }
        black_box(&self.outputs);
        black_box(&self.valid);
        self.outputs
            .iter()
            .zip(&self.valid)
            .fold(0u64, |a, (bytes, good)| {
                a.rotate_left(7) ^ checksum(bytes) ^ u64::from(*good)
            })
    }
    fn check(&mut self) -> Result<(), String> {
        for i in 0..self.raw.len() {
            if self.valid[i] != self.expected[i].is_some()
                || self.outputs[i] != self.expected[i].unwrap_or([0; 32])
            {
                return Err(format!(
                    "independent X25519 record {i} differs from scalar answer"
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_hundred_record_controls_match_every_result_and_checksum() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            let p = Params {
                batch: 100,
                message_len: 65,
                seed: 91,
                pattern,
                distinct: true,
            };
            for pair in cases().chunks(2) {
                let mut scalar = (pair[0].prepare)(&p).unwrap();
                let mut batch = (pair[1].prepare)(&p).unwrap();
                assert_eq!(scalar.operations_per_run(), 100);
                assert_eq!(batch.operations_per_run(), 100);
                for round in 0..2 {
                    assert_eq!(scalar.run(round), batch.run(round));
                    scalar.check().unwrap();
                    batch.check().unwrap();
                }
            }
        }
    }
}
