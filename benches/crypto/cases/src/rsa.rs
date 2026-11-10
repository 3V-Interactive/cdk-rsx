//! RSA controls over fixed independently signed public fixtures.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_rsa::{Backend, PreparedPublicKey, PublicKey};
use std::hint::black_box;

#[derive(Clone, Copy)]
enum Mode {
    Message,
    Digest,
    PreparedMessage,
    PreparedDigest,
    WithinCallMessage,
    WithinCallDigest,
    Parse,
    Prepare,
}
struct Row {
    modulus: [u8; 384],
    message: Vec<u8>,
    digest: [u8; 32],
    signature: [u8; 384],
    key: PublicKey,
    prepared: PreparedPublicKey,
    expected: bool,
}
struct Rsa {
    rows: Vec<Row>,
    mode: Mode,
    backend: Backend,
    results: Vec<bool>,
    parsed: Vec<Option<PublicKey>>,
    prepared: Vec<Option<PreparedPublicKey>>,
    ran: bool,
}

fn prepare(p: &Params, mode: Mode, backend: Backend) -> Result<Box<dyn Operation>, String> {
    if p.batch == 0 || p.batch > 500 {
        return Err("RSA batch must be 1..=500".into());
    }
    if matches!(mode, Mode::Parse | Mode::Prepare) && p.pattern != Pattern::Valid {
        return Err("RSA parse/preparation controls require the valid pattern".into());
    }
    if matches!(mode, Mode::WithinCallMessage | Mode::WithinCallDigest) && p.distinct {
        return Err("RSA within-call key reuse requires the repeated-key population".into());
    }
    let fixture: &[u8] = if p.distinct {
        if p.message_len != 256 {
            return Err("distinct RSA fixtures require message_len=256".into());
        }
        include_bytes!("../../../../cdk-rsx/ver1/crates/crypto/rsa/fixtures/cohort.bin")
    } else {
        match p.message_len {
            32 => include_bytes!("../../../../cdk-rsx/ver1/crates/crypto/rsa/fixtures/repeated-32.bin"),
            128 => include_bytes!("../../../../cdk-rsx/ver1/crates/crypto/rsa/fixtures/repeated-128.bin"),
            256 => include_bytes!("../../../../cdk-rsx/ver1/crates/crypto/rsa/fixtures/repeated-256.bin"),
            512 => include_bytes!("../../../../cdk-rsx/ver1/crates/crypto/rsa/fixtures/repeated-512.bin"),
            2048 => include_bytes!("../../../../cdk-rsx/ver1/crates/crypto/rsa/fixtures/repeated-2048.bin"),
            _ => {
                return Err(
                    "repeated RSA fixtures support32/128/256/512/2048-byte messages".into(),
                );
            }
        }
    };
    let stride = 384 + p.message_len + 32 + 384;
    let mut rows = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let offset = if p.distinct {
            ((i + (p.seed as usize % 500)) % 500) * stride
        } else {
            0
        };
        let bytes = &fixture[offset..offset + stride];
        let modulus: [u8; 384] = bytes[..384].try_into().unwrap();
        let mut message = bytes[384..384 + p.message_len].to_vec();
        let mut digest: [u8; 32] = bytes[384 + p.message_len..416 + p.message_len]
            .try_into()
            .unwrap();
        let signature: [u8; 384] = bytes[416 + p.message_len..].try_into().unwrap();
        let expected = match p.pattern {
            Pattern::Valid => true,
            Pattern::Invalid => false,
            Pattern::Mixed => i % 2 == 0,
        };
        if !expected {
            message[0] ^= 1;
            digest[0] ^= 1;
        }
        let key =
            PublicKey::from_modulus(&modulus).map_err(|e| format!("RSA fixture key: {e:?}"))?;
        let prepared =
            PreparedPublicKey::new(&key).map_err(|e| format!("RSA preparation: {e:?}"))?;
        if key.verify_digest(&digest, &signature, Backend::Baseline) != expected
            || key.verify(&message, &signature, Backend::Baseline) != expected
        {
            return Err("RSA fixture failed its reference check".into());
        }
        rows.push(Row {
            modulus,
            message,
            digest,
            signature,
            key,
            prepared,
            expected,
        });
    }
    Ok(Box::new(Rsa {
        rows,
        mode,
        backend,
        results: vec![false; p.batch],
        parsed: (0..p.batch).map(|_| None).collect(),
        prepared: (0..p.batch).map(|_| None).collect(),
        ran: false,
    }))
}

impl Operation for Rsa {
    fn operations_per_run(&self) -> usize {
        self.rows.len()
    }
    fn run(&mut self, iteration: u64) -> u64 {
        let mut checksum = iteration;
        // This preparation is inside the actual call and body interval. It is
        // discarded after every run, including any same-message warmup run.
        let within_call = if matches!(self.mode, Mode::WithinCallMessage | Mode::WithinCallDigest) {
            let key = PublicKey::from_modulus(black_box(&self.rows[0].modulus)).unwrap();
            Some(PreparedPublicKey::new(black_box(&key)).unwrap())
        } else {
            None
        };
        for (i, row) in black_box(&self.rows).iter().enumerate() {
            let actual = match self.mode {
                Mode::Message => PublicKey::from_modulus(black_box(&row.modulus))
                    .unwrap()
                    .verify(
                        black_box(&row.message),
                        black_box(&row.signature),
                        self.backend,
                    ),
                Mode::Digest => PublicKey::from_modulus(black_box(&row.modulus))
                    .unwrap()
                    .verify_digest(
                        black_box(&row.digest),
                        black_box(&row.signature),
                        self.backend,
                    ),
                Mode::PreparedMessage => row.prepared.verify(
                    black_box(&row.message),
                    black_box(&row.signature),
                    self.backend,
                ),
                Mode::PreparedDigest => row.prepared.verify_digest(
                    black_box(&row.digest),
                    black_box(&row.signature),
                    self.backend,
                ),
                Mode::WithinCallMessage => within_call.as_ref().unwrap().verify(
                    black_box(&row.message),
                    black_box(&row.signature),
                    self.backend,
                ),
                Mode::WithinCallDigest => within_call.as_ref().unwrap().verify_digest(
                    black_box(&row.digest),
                    black_box(&row.signature),
                    self.backend,
                ),
                Mode::Parse => {
                    self.parsed[i] =
                        Some(PublicKey::from_modulus(black_box(&row.modulus)).unwrap());
                    black_box(&self.parsed[i]);
                    true
                }
                Mode::Prepare => {
                    self.prepared[i] = Some(PreparedPublicKey::new(black_box(&row.key)).unwrap());
                    black_box(&self.prepared[i]);
                    true
                }
            };
            self.results[i] = black_box(actual);
            checksum = checksum.rotate_left(3) ^ actual as u64;
        }
        black_box(&self.results);
        self.ran = true;
        checksum
    }
    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("RSA operation has not run".into());
        }
        for (i, row) in self.rows.iter().enumerate() {
            let ok = match self.mode {
                Mode::Parse => self.parsed[i]
                    .as_ref()
                    .is_some_and(|k| k.modulus() == &row.modulus),
                Mode::Prepare => self.prepared[i].as_ref().is_some_and(|k| {
                    k.verify_digest(&row.digest, &row.signature, Backend::Baseline)
                }),
                _ => self.results[i] == row.expected,
            };
            if !ok {
                return Err(format!("RSA output mismatch at row{i}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn driver_counts_the_rsa_cohort_once_at_every_supported_batch() {
        for batch in [1, 8, 32, 128, 500] {
            let params = Params {
                message_len: 256,
                batch,
                seed: 7,
                pattern: Pattern::Valid,
                distinct: true,
            };
            let mut operation = outer4_digest(&params).unwrap();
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
                "a full RSA cohort must not run per logical record"
            );
            assert_eq!(completed, batch);
            operation.check().unwrap();
        }
    }

    #[test]
    fn public_candidates_check_all_distinct_records_and_within_call_populations() {
        type Factory = fn(&Params) -> Result<Box<dyn Operation>, String>;
        for (case, distinct) in [
            (public31_message as Factory, true),
            (public31_compact_digest as Factory, true),
            (public31_within_call_message as Factory, false),
            (public31_compact_within_call_digest as Factory, false),
        ] {
            for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                let params = Params {
                    message_len: 256,
                    batch: 100,
                    seed: 11,
                    pattern,
                    distinct,
                };
                let mut operation = case(&params).unwrap();
                assert_eq!(operation.operations_per_run(), 100);
                black_box(operation.run(0));
                operation.check().unwrap();
                // Every run reconstructs its within-call context when applicable.
                black_box(operation.run(1));
                operation.check().unwrap();
            }
        }
        let distinct = Params {
            message_len: 256,
            batch: 100,
            seed: 0,
            pattern: Pattern::Valid,
            distinct: true,
        };
        assert!(public31_within_call_message(&distinct).is_err());
        assert!(public31_compact_within_call_digest(&distinct).is_err());
    }
}

macro_rules! adapter {
    ($f:ident,$m:ident,$b:ident) => {
        fn $f(p: &Params) -> Result<Box<dyn Operation>, String> {
            prepare(p, Mode::$m, Backend::$b)
        }
    };
}
adapter!(baseline_message, Message, Baseline);
adapter!(outer4_message, Message, Outer4);
adapter!(baseline_digest, Digest, Baseline);
adapter!(outer4_digest, Digest, Outer4);
adapter!(baseline_prepared_message, PreparedMessage, Baseline);
adapter!(outer4_prepared_message, PreparedMessage, Outer4);
adapter!(baseline_prepared_digest, PreparedDigest, Baseline);
adapter!(outer4_prepared_digest, PreparedDigest, Outer4);
adapter!(public31_message, Message, Public31);
adapter!(public31_digest, Digest, Public31);
adapter!(public31_prepared_message, PreparedMessage, Public31);
adapter!(public31_prepared_digest, PreparedDigest, Public31);
adapter!(public31_within_call_message, WithinCallMessage, Public31);
adapter!(public31_within_call_digest, WithinCallDigest, Public31);
adapter!(public31_compact_message, Message, Public31Compact);
adapter!(public31_compact_digest, Digest, Public31Compact);
adapter!(
    public31_compact_within_call_message,
    WithinCallMessage,
    Public31Compact
);
adapter!(
    public31_compact_within_call_digest,
    WithinCallDigest,
    Public31Compact
);
adapter!(parse, Parse, Baseline);
adapter!(prepare_key, Prepare, Baseline);

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "rsa3072.baseline.fresh.message",
            description: "PSS fixed-profile parse+message verify, baseline i31",
            prepare: baseline_message,
        },
        Case {
            id: "rsa3072.outer4.fresh.message",
            description: "Same work with fully unrolled inner/four outer Montgomery loops",
            prepare: outer4_message,
        },
        Case {
            id: "rsa3072.baseline.fresh.digest",
            description: "PSS parse+prehash verify, baseline i31",
            prepare: baseline_digest,
        },
        Case {
            id: "rsa3072.outer4.fresh.digest",
            description: "PSS parse+prehash verify, outer4 i31",
            prepare: outer4_digest,
        },
        Case {
            id: "rsa3072.public31.fresh.message",
            description: "PSS parse+message verify, fixed public i31/full-inner/outer4",
            prepare: public31_message,
        },
        Case {
            id: "rsa3072.public31.fresh.digest",
            description: "PSS parse+prehash verify, fixed public i31/full-inner/outer4",
            prepare: public31_digest,
        },
        Case {
            id: "rsa3072.public31-compact.fresh.message",
            description: "PSS parse+message verify, fixed public i31/inner4/outer1",
            prepare: public31_compact_message,
        },
        Case {
            id: "rsa3072.public31-compact.fresh.digest",
            description: "PSS parse+prehash verify, fixed public i31/inner4/outer1",
            prepare: public31_compact_digest,
        },
        Case {
            id: "rsa3072.public31.within-call-key.message",
            description: "Repeated exact tuple; validate/prepare one key inside each call, message verify",
            prepare: public31_within_call_message,
        },
        Case {
            id: "rsa3072.public31.within-call-key.digest",
            description: "Repeated exact tuple; validate/prepare one key inside each call, prehash verify",
            prepare: public31_within_call_digest,
        },
        Case {
            id: "rsa3072.public31-compact.within-call-key.message",
            description: "Repeated exact tuple; prepare key inside each call, compact message verify",
            prepare: public31_compact_within_call_message,
        },
        Case {
            id: "rsa3072.public31-compact.within-call-key.digest",
            description: "Repeated exact tuple; prepare key inside each call, compact prehash verify",
            prepare: public31_compact_within_call_digest,
        },
        Case {
            id: "rsa3072.baseline.prepared.message",
            description: "PSS message verify, reused native modulus/R2",
            prepare: baseline_prepared_message,
        },
        Case {
            id: "rsa3072.outer4.prepared.message",
            description: "PSS message verify, reused native modulus/R2, outer4",
            prepare: outer4_prepared_message,
        },
        Case {
            id: "rsa3072.baseline.prepared.digest",
            description: "PSS prehash verify, reused native modulus/R2",
            prepare: baseline_prepared_digest,
        },
        Case {
            id: "rsa3072.outer4.prepared.digest",
            description: "PSS prehash verify, reused native modulus/R2, outer4",
            prepare: outer4_prepared_digest,
        },
        Case {
            id: "rsa3072.public31.prepared.message",
            description: "Prior-call prepared modulus/R2; fixed public i31 message verify",
            prepare: public31_prepared_message,
        },
        Case {
            id: "rsa3072.public31.prepared.digest",
            description: "Prior-call prepared modulus/R2; fixed public i31 prehash verify",
            prepare: public31_prepared_digest,
        },
        Case {
            id: "rsa3072.parse",
            description: "Validate and own exact384-byte unsigned modulus",
            prepare: parse,
        },
        Case {
            id: "rsa3072.prepare",
            description: "Construct immutable824-byte native modulus/R2 context",
            prepare: prepare_key,
        },
    ]
}
