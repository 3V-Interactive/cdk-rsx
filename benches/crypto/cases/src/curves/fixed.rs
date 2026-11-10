//! One local b and independent peer A inputs. Import, output initialization and
//! any inversion workspace allocation execute inside each measured invocation.
use super::*;

pub(super) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "x25519.dh.one-local-key.fresh-call.scalar-cohort",
            description: "one local b, independent peers A; raw-secret import and output initialization inside call",
            prepare: |p| prepare(p, false),
        },
        Case {
            id: "x25519.dh.one-local-key.fresh-call.batch-inversion-experimental",
            description: "one local b, independent peers A; import, output and final-inversion scratch initialization inside call",
            prepare: |p| prepare(p, true),
        },
    ]
}

struct Cohort {
    raw_secret: [u8; 32],
    peers: Vec<[u8; 32]>,
    expected: Vec<Option<[u8; 32]>>,
    batch: bool,
    outputs: Vec<[u8; 32]>,
    valid: Vec<bool>,
    ran: bool,
}

fn prepare(p: &Params, batch: bool) -> Result<Box<dyn Operation>, String> {
    check_params(p)?;
    let raw_secret = seed(p, 0, 1);
    let secret = x::SecretKey::from_bytes(raw_secret);
    let peers: Vec<_> = (0..p.batch)
        .map(|i| {
            if invalid(p.pattern, i) {
                [0; 32]
            } else {
                *x::SecretKey::from_bytes(seed(p, i, 2))
                    .public_key()
                    .as_bytes()
            }
        })
        .collect();
    let expected = peers
        .iter()
        .map(|peer| {
            secret
                .agree(&x::PublicKey::from_bytes(*peer))
                .ok()
                .map(|shared| *shared.as_bytes())
        })
        .collect();
    Ok(Box::new(Cohort {
        raw_secret,
        peers,
        expected,
        batch,
        outputs: Vec::new(),
        valid: Vec::new(),
        ran: false,
    }))
}

impl Operation for Cohort {
    fn operations_per_run(&self) -> usize {
        self.peers.len()
    }
    fn run(&mut self, _: u64) -> u64 {
        self.outputs = Vec::new();
        self.valid = Vec::new();
        self.outputs = vec![[0; 32]; self.peers.len()];
        self.valid = vec![false; self.peers.len()];
        let secret = x::SecretKey::from_bytes(black_box(self.raw_secret));
        if self.batch {
            let mut scratch: Vec<_> = (0..self.peers.len())
                .map(|_| x::BatchScratch::default())
                .collect();
            secret
                .agree_batch_experimental(
                    black_box(&self.peers),
                    black_box(&mut self.outputs),
                    black_box(&mut self.valid),
                    black_box(&mut scratch),
                )
                .unwrap();
        } else {
            for ((peer, output), valid) in black_box(&self.peers)
                .iter()
                .zip(&mut self.outputs)
                .zip(&mut self.valid)
            {
                match secret.agree(&x::PublicKey::from_bytes(*peer)) {
                    Ok(shared) => {
                        *output = *shared.as_bytes();
                        *valid = true;
                    }
                    Err(x::Error::NonContributory) => {
                        *output = [0; 32];
                        *valid = false;
                    }
                    Err(error) => panic!("unexpected scalar error: {error:?}"),
                }
            }
        }
        self.ran = true;
        black_box(&self.outputs);
        black_box(&self.valid);
        self.outputs
            .iter()
            .zip(&self.valid)
            .fold(0u64, |sum, (output, valid)| {
                sum.rotate_left(7) ^ checksum(output) ^ u64::from(*valid)
            })
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("fresh X25519 cohort has not run".into());
        }
        for i in 0..self.peers.len() {
            if self.valid[i] != self.expected[i].is_some()
                || self.outputs[i] != self.expected[i].unwrap_or([0; 32])
            {
                return Err(format!(
                    "fresh X25519 cohort record {i} differs from scalar answer"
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
    fn hundred_fresh_peers_preserve_all_outputs_on_repeated_calls() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            let p = Params {
                message_len: 256,
                batch: 100,
                seed: 1,
                pattern,
                distinct: true,
            };
            let mut scalar = prepare(&p, false).unwrap();
            let mut batch = prepare(&p, true).unwrap();
            assert_eq!(scalar.operations_per_run(), 100);
            assert_eq!(batch.operations_per_run(), 100);
            assert!(scalar.check().is_err());
            assert!(batch.check().is_err());
            for round in 0..2 {
                assert_eq!(scalar.run(round), batch.run(round));
                scalar.check().unwrap();
                batch.check().unwrap();
            }
        }
    }
}
