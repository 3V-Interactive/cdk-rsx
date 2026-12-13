//! Upstream-signed, independently verified records. Only raw bytes are staged.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_lean_sphincs::{
    MESSAGE_SIZE, PUBLIC_KEY_SIZE, SIGNATURE_SIZE, verify_bytes, verify_bytes_fixed,
    verify_bytes_paired,
};
use std::hint::black_box;

const RECORD: usize = PUBLIC_KEY_SIZE + MESSAGE_SIZE + SIGNATURE_SIZE;
const DISTINCT: &[u8; RECORD * 100] = include_bytes!("distinct.bin");
const FIRST_COUNTER_LOW: usize = PUBLIC_KEY_SIZE + MESSAGE_SIZE + 18 + 16 * 198 + 3;

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "lean-sphincs.verify",
            description: "leanVM 05d8a464 direct verification, size 36, invalid final path",
            prepare: |p| prepare(p, Verifier::Scalar, false),
        },
        Case {
            id: "lean-sphincs.verify.fixed",
            description: "leanSPHINCS direct verification with fixed Keccak inputs, size 36, invalid final path",
            prepare: |p| prepare(p, Verifier::Fixed, false),
        },
        Case {
            id: "lean-sphincs.verify.early",
            description: "leanSPHINCS direct verification, size 36, invalid first WOTS+C counter",
            prepare: |p| prepare(p, Verifier::Scalar, true),
        },
        Case {
            id: "lean-sphincs.verify.paired",
            description: "leanSPHINCS direct verification with paired FORS and WOTS+C Keccak, size 36, invalid final path",
            prepare: |p| prepare(p, Verifier::Paired, false),
        },
    ]
}

enum Verifier {
    Scalar,
    Fixed,
    Paired,
}

struct Direct {
    records: Vec<u8>,
    expected: Vec<bool>,
    actual: Vec<bool>,
    verifier: Verifier,
    ran: bool,
}

fn prepare(p: &Params, verifier: Verifier, early: bool) -> Result<Box<dyn Operation>, String> {
    if p.message_len != MESSAGE_SIZE || !(1..=500).contains(&p.batch) {
        return Err("leanSPHINCS requires 36-byte messages and batch 1..=500".into());
    }
    if p.distinct && p.batch > DISTINCT.len() / RECORD {
        return Err("leanSPHINCS has 100 distinct upstream signers".into());
    }
    // Always use the same prefix as the upstream proof fixture. The repeated
    // control copies row zero. Every invocation still checks every signature.
    let mut records = Vec::with_capacity(RECORD * p.batch);
    let mut expected = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let start = if p.distinct { i * RECORD } else { 0 };
        records.extend_from_slice(&DISTINCT[start..start + RECORD]);
        let valid = match p.pattern {
            Pattern::Valid => true,
            Pattern::Invalid => false,
            Pattern::Mixed => i % 2 == 0,
        };
        if !valid {
            let at = if early { FIRST_COUNTER_LOW } else { RECORD - 1 };
            records[i * RECORD + at] ^= 1;
        }
        expected.push(valid);
    }
    Ok(Box::new(Direct {
        records,
        expected,
        actual: vec![false; p.batch],
        verifier,
        ran: false,
    }))
}

impl Operation for Direct {
    fn operations_per_run(&self) -> usize {
        self.expected.len()
    }

    fn run(&mut self, iteration: u64) -> u64 {
        let mut checksum = iteration;
        for (row, result) in black_box(&self.records)
            .as_chunks::<RECORD>()
            .0
            .iter()
            .zip(&mut self.actual)
        {
            let (pk, rest) = row.split_at(PUBLIC_KEY_SIZE);
            let (message, signature) = rest.split_at(MESSAGE_SIZE);
            *result = black_box(match self.verifier {
                Verifier::Scalar => verify_bytes(pk, message, signature),
                Verifier::Fixed => verify_bytes_fixed(pk, message, signature),
                Verifier::Paired => verify_bytes_paired(pk, message, signature),
            });
            checksum = checksum.rotate_left(7) ^ u64::from(*result);
        }
        self.ran = true;
        checksum
    }

    fn check(&mut self) -> Result<(), String> {
        if !std::mem::take(&mut self.ran) || self.actual != self.expected {
            return Err("missing or incorrect leanSPHINCS verification verdict".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn paired_rejects_all_upstream_counter_mutations() {
        let p = Params {
            message_len: MESSAGE_SIZE,
            batch: 100,
            seed: 0,
            pattern: Pattern::Invalid,
            distinct: true,
        };
        let mut op = prepare(&p, Verifier::Paired, true).unwrap();
        op.run(0);
        op.check().unwrap();
    }

    #[test]
    fn complete_upstream_cohort_and_failures() {
        let keys: BTreeSet<_> = DISTINCT
            .as_chunks::<RECORD>()
            .0
            .iter()
            .map(|r| &r[..36])
            .collect();
        let messages: BTreeSet<_> = DISTINCT
            .as_chunks::<RECORD>()
            .0
            .iter()
            .map(|r| &r[36..72])
            .collect();
        assert_eq!((keys.len(), messages.len()), (100, 100));
        for case in cases() {
            let mut p = Params {
                message_len: 36,
                batch: 100,
                seed: 0,
                pattern: Pattern::Valid,
                distinct: true,
            };
            for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                p.pattern = pattern;
                let mut op = (case.prepare)(&p).unwrap();
                assert_eq!(op.operations_per_run(), p.batch);
                assert!(op.check().is_err());
                op.run(0);
                op.check().unwrap();
                assert!(op.check().is_err());
            }
            p.batch = 101;
            assert!((case.prepare)(&p).is_err());
            p.distinct = false;
            p.batch = 500;
            assert!((case.prepare)(&p).is_ok());
            p.batch = 2;
            let mut op = (case.prepare)(&p).unwrap();
            for i in 0..2 {
                op.run(i);
                op.check().unwrap();
            }
            p.message_len = 35;
            assert!((case.prepare)(&p).is_err());
        }
    }
}

#[cfg(test)]
mod client;
