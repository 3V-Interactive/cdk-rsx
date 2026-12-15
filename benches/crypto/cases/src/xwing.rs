//! X-Wing KEM only. Each row uses public deterministic lab inputs.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_hash::blake3;
use cdk_rsx_crypto_xwing::{
    CIPHERTEXT_BYTES, Ciphertext, EncapsulationKey, PUBLIC_KEY_BYTES, SharedSecret,
    keygen_from_seed,
};
use std::hint::black_box;

#[derive(Clone, Copy)]
enum Mode {
    Keygen,
    Encap,
    Decap,
    OneSeed,
    OneKey,
    Prepared,
}

struct Row {
    seed: [u8; 32],
    coins: [u8; 64],
    public: [u8; PUBLIC_KEY_BYTES],
    ct: [u8; CIPHERTEXT_BYTES],
    expected: SharedSecret,
}

enum Output {
    Public(Vec<[u8; PUBLIC_KEY_BYTES]>),
    Encapsulated(Vec<([u8; CIPHERTEXT_BYTES], Option<SharedSecret>)>),
    Decapsulated(Vec<Option<SharedSecret>>),
}

struct Batch {
    mode: Mode,
    rows: Vec<Row>,
    output: Output,
    complete: bool,
}

fn prepare(p: &Params, mode: Mode) -> Result<Box<dyn Operation>, String> {
    if !(1..=500).contains(&p.batch) || p.message_len != 32 {
        return Err("X-Wing needs a batch of 1..=500 and size 32".into());
    }
    if matches!(mode, Mode::Keygen | Mode::Encap) && p.pattern != Pattern::Valid {
        return Err("invalid and mixed inputs require decapsulation".into());
    }
    let entropy = |i: usize, domain: &[u8], out: &mut [u8]| {
        let mut h = blake3::Hasher::new();
        h.update(b"rsx/xwing/v1");
        h.update(domain);
        h.update(&p.seed.to_le_bytes());
        h.update(&(i as u64).to_le_bytes());
        h.finalize_xof().fill(out);
    };
    let same_key = matches!(mode, Mode::OneSeed | Mode::OneKey | Mode::Prepared);
    let mut rows = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let id = if p.distinct { i } else { 0 };
        let mut seed = [0; 32];
        let mut coins = [0; 64];
        entropy(if same_key { 0 } else { id }, b"key", &mut seed);
        entropy(id, b"coins", &mut coins);
        let pair = keygen_from_seed(&seed);
        let (original, secret) = pair.public.encapsulate_from_seed(&coins);
        let mut ct = original.to_bytes();
        let invalid = p.pattern == Pattern::Invalid || p.pattern == Pattern::Mixed && i % 2 == 1;
        if invalid {
            ct[0] ^= 1;
        }
        let decoded = Ciphertext::from_bytes(&ct).unwrap();
        let expected = pair
            .secret
            .decapsulate(&decoded)
            .map_err(|e| format!("{e:?}"))?;
        if invalid == (expected.as_bytes() == secret.as_bytes()) {
            return Err(format!("X-Wing fixture failed at {i}"));
        }
        rows.push(Row {
            seed,
            coins,
            public: pair.public.to_bytes(),
            ct,
            expected,
        });
    }
    let output = match mode {
        Mode::Keygen => Output::Public(vec![[0; PUBLIC_KEY_BYTES]; p.batch]),
        Mode::Encap => Output::Encapsulated(
            (0..p.batch)
                .map(|_| ([0; CIPHERTEXT_BYTES], None))
                .collect(),
        ),
        _ => Output::Decapsulated((0..p.batch).map(|_| None).collect()),
    };
    Ok(Box::new(Batch {
        mode,
        rows,
        output,
        complete: false,
    }))
}

impl Operation for Batch {
    fn operations_per_run(&self) -> usize {
        self.rows.len()
    }

    fn run(&mut self, mut checksum: u64) -> u64 {
        match &mut self.output {
            Output::Public(out) => {
                for (row, value) in self.rows.iter().zip(out) {
                    let kp = keygen_from_seed(black_box(&row.seed));
                    *value = black_box(&kp).public.to_bytes();
                    checksum = checksum.rotate_left(7) ^ u64::from(black_box(value)[0]);
                }
            }
            Output::Encapsulated(out) => {
                for (row, value) in self.rows.iter().zip(out) {
                    let pk = EncapsulationKey::from_bytes(black_box(&row.public)).unwrap();
                    let (ct, ss) = pk.encapsulate_from_seed(black_box(&row.coins));
                    *value = (ct.to_bytes(), Some(ss));
                    checksum = checksum.rotate_left(7) ^ u64::from(black_box(value).0[0]);
                }
            }
            Output::Decapsulated(out) => {
                // Both seed expansion and optional matrix preparation are inside the timer.
                let key = matches!(self.mode, Mode::OneKey | Mode::Prepared)
                    .then(|| keygen_from_seed(black_box(&self.rows[0].seed)).secret);
                let prepared = key
                    .as_ref()
                    .filter(|_| matches!(self.mode, Mode::Prepared))
                    .map(|k| k.prepare());
                for (row, value) in self.rows.iter().zip(out) {
                    let ct = Ciphertext::from_bytes(black_box(&row.ct)).unwrap();
                    let ss = if let Some(k) = &prepared {
                        k.decapsulate(&ct)
                    } else if let Some(k) = &key {
                        k.decapsulate(&ct)
                    } else {
                        keygen_from_seed(black_box(&row.seed))
                            .secret
                            .decapsulate(&ct)
                    }
                    .unwrap();
                    let result = value.insert(ss);
                    checksum = checksum.rotate_left(7) ^ u64::from(black_box(result).as_bytes()[0]);
                }
            }
        }
        self.complete = true;
        checksum
    }

    fn check(&mut self) -> Result<(), String> {
        if !self.complete {
            return Err("no completed X-Wing operation".into());
        }
        for (i, row) in self.rows.iter().enumerate() {
            let correct = match &self.output {
                Output::Public(out) => out[i] == row.public,
                Output::Encapsulated(out) => {
                    out[i].0 == row.ct
                        && out[i]
                            .1
                            .as_ref()
                            .is_some_and(|s| s.as_bytes() == row.expected.as_bytes())
                }
                Output::Decapsulated(out) => out[i]
                    .as_ref()
                    .is_some_and(|s| s.as_bytes() == row.expected.as_bytes()),
            };
            if !correct {
                return Err(format!("X-Wing result mismatch at {i}"));
            }
        }
        self.complete = false;
        Ok(())
    }
}

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "xwing.keygen",
            description: "Expand seeds, export public keys and drop secret keys",
            prepare: |p| prepare(p, Mode::Keygen),
        },
        Case {
            id: "xwing.encapsulate",
            description: "Validate public keys and encapsulate",
            prepare: |p| prepare(p, Mode::Encap),
        },
        Case {
            id: "xwing.decapsulate",
            description: "Expand recipient seeds and decapsulate",
            prepare: |p| prepare(p, Mode::Decap),
        },
        Case {
            id: "xwing.decapsulate.one-seed",
            description: "One recipient, re-expand the seed for every ciphertext",
            prepare: |p| prepare(p, Mode::OneSeed),
        },
        Case {
            id: "xwing.decapsulate.one-key",
            description: "One recipient, expand the seed once in the call",
            prepare: |p| prepare(p, Mode::OneKey),
        },
        Case {
            id: "xwing.decapsulate.prepared",
            description: "One recipient, expand seed then cache the decapsulation matrix",
            prepare: |p| prepare(p, Mode::Prepared),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_all_modes_and_implicit_rejection() {
        for case in cases() {
            for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                let p = Params {
                    batch: 5,
                    message_len: 32,
                    seed: 77,
                    distinct: true,
                    pattern,
                };
                let r = (case.prepare)(&p);
                if pattern != Pattern::Valid && !case.id.starts_with("xwing.decapsulate") {
                    assert!(r.is_err());
                    continue;
                }
                let mut op = r.unwrap();
                assert_eq!(op.operations_per_run(), 5);
                assert!(op.check().is_err());
                for i in 0..2 {
                    op.run(i);
                    op.check().unwrap();
                }
            }
        }
    }
}
