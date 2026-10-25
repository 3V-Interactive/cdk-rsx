//! Fresh raw-key Q-window candidates, fixed G8 and bounded 100-key table tiles.
//! No key is parsed/prepared before run; setup allocates only input-independent
//! caller scratch. Actual Wire endpoints must also charge constructors/cleanup.
use super::{Case, Error, Operation, POLICY, Params, black_box, secp};
const TILE: usize = 100;

macro_rules! prepare_case {
    ($name:ident,$w:literal,$o:literal,$t:literal,$wide:expr) => {
        fn $name(params: &Params) -> Result<Box<dyn Operation>, String> {
            Ok(Box::new(QWindowCohort::<$w, $o, $t>::new(params, $wide)?))
        }
    };
}
prepare_case!(q3_33, 3, 2, 1, false);
prepare_case!(q3_65, 3, 2, 1, true);
prepare_case!(q4_33, 4, 4, 3, false);
prepare_case!(q4_65, 4, 4, 3, true);
prepare_case!(q5_33, 5, 8, 7, false);
prepare_case!(q5_65, 5, 8, 7, true);
prepare_case!(q6_33, 6, 16, 15, false);
prepare_case!(q6_65, 6, 16, 15, true);

/// Proposed exports only; root explicitly registers selected candidate cases.
pub(crate) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-packed-q3-g8-33",
            description: "fresh compressed keys; packed Q width 3, fixed G8, one field inverse per 100-key tile",
            prepare: q3_33,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-packed-q3-g8-65",
            description: "fresh uncompressed keys; packed Q width 3, fixed G8, one field inverse per 100-key tile",
            prepare: q3_65,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-packed-q4-g8-33",
            description: "fresh compressed keys; packed Q width 4, fixed G8, one field inverse per 100-key tile",
            prepare: q4_33,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-packed-q4-g8-65",
            description: "fresh uncompressed keys; packed Q width 4, fixed G8, one field inverse per 100-key tile",
            prepare: q4_65,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-packed-q5-g8-33",
            description: "matched fresh compressed Q width 5 control, fixed G8 and packed factory",
            prepare: q5_33,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-packed-q5-g8-65",
            description: "matched fresh uncompressed Q width 5 control, fixed G8 and packed factory",
            prepare: q5_65,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-packed-q6-g8-33",
            description: "fresh compressed keys; packed Q width 6, fixed G8, one field inverse per 100-key tile",
            prepare: q6_33,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-packed-q6-g8-65",
            description: "fresh uncompressed keys; packed Q width 6, fixed G8, one field inverse per 100-key tile",
            prepare: q6_65,
        },
    ]
}

struct Row {
    key: Vec<u8>,
    digest: [u8; 32],
    signature: [u8; 64],
    hint: [u8; 32],
    expected: bool,
}
struct QWindowCohort<const W: usize, const O: usize, const T: usize> {
    rows: Vec<Row>,
    workspace: Box<secp::FreshEcdsaQWindowWorkspace<TILE, W, O, T>>,
    verdicts: Vec<bool>,
    outputs: Vec<Option<Result<bool, Error>>>,
}
impl<const W: usize, const O: usize, const T: usize> QWindowCohort<W, O, T> {
    fn new(params: &Params, uncompressed: bool) -> Result<Self, String> {
        if params.batch == 0 || params.batch > 500 {
            return Err("fresh Q cohorts require 1..500 records".into());
        }
        let rows = super::sources(params)?
            .into_iter()
            .map(|r| {
                let key = if uncompressed {
                    secp::EcdsaPublicKey::from_sec1(&r.key)
                        .unwrap()
                        .to_uncompressed()
                        .to_vec()
                } else {
                    r.key.to_vec()
                };
                let hint = secp::Signature::from_bytes(&r.signature)
                    .unwrap()
                    .inverse_hint()
                    .to_bytes();
                let mut digest = r.digest;
                if !r.expected {
                    digest[0] ^= 1;
                }
                Row {
                    key,
                    digest,
                    signature: r.signature,
                    hint,
                    expected: r.expected,
                }
            })
            .collect();
        Ok(Self {
            rows,
            workspace: Box::new(Default::default()),
            verdicts: vec![false; params.batch],
            outputs: vec![None; params.batch],
        })
    }
}
impl<const W: usize, const O: usize, const T: usize> Operation for QWindowCohort<W, O, T> {
    fn operations_per_run(&self) -> usize {
        self.rows.len()
    }
    fn run(&mut self, _: u64) -> u64 {
        let mut sum = 0u64;
        for (tile, rows) in self.rows.chunks(TILE).enumerate() {
            let empty = secp::FreshEcdsaItem {
                public_key: &[],
                digest: &[],
                signature: &[],
                inverse_hint: &[],
            };
            let mut items = [empty; TILE];
            for (item, row) in items.iter_mut().zip(rows) {
                let row = black_box(row);
                *item = secp::FreshEcdsaItem {
                    public_key: &row.key,
                    digest: &row.digest,
                    signature: &row.signature,
                    inverse_hint: &row.hint,
                };
            }
            let offset = tile * TILE;
            let verdicts = &mut self.verdicts[offset..offset + rows.len()];
            let result = secp::verify_fresh_qwindow_batch_prehash_with_hints(
                black_box(&items[..rows.len()]),
                POLICY,
                &mut self.workspace,
                verdicts,
            );
            black_box(&result);
            for (i, &valid) in black_box(verdicts).iter().enumerate() {
                let verdict = result.map(|_| valid).map_err(|e| e.error);
                self.outputs[offset + i] = Some(black_box(verdict));
                sum = sum.wrapping_add(super::checksum(verdict));
            }
        }
        black_box(&self.outputs);
        sum
    }
    fn check(&mut self) -> Result<(), String> {
        for (i, row) in self.rows.iter().enumerate() {
            if self.outputs[i] != Some(Ok(row.expected)) {
                return Err(format!(
                    "QW{W} row {i}: {:?}, expected {}",
                    self.outputs[i], row.expected
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_crypto_bench_api::Pattern;
    #[test]
    fn all_q_widths_encodings_and_requested_cohort_sizes_complete_every_record() {
        for batch in [1, 8, 32, 100, 128, 500] {
            for case in cases() {
                let params = Params {
                    message_len: 256,
                    batch,
                    seed: 832,
                    pattern: Pattern::Mixed,
                    distinct: true,
                };
                let mut op = (case.prepare)(&params).unwrap();
                assert_eq!(op.operations_per_run(), batch);
                assert_eq!(op.run(0), (batch as u64 + 1) / 2, "{} N={batch}", case.id);
                op.check().unwrap();
            }
        }
    }
    #[test]
    fn hundred_repeated_key_rows_still_rebuild_all_q_tables_on_repeated_runs() {
        for case in cases() {
            let params = Params {
                message_len: 32,
                batch: 100,
                seed: 91,
                pattern: Pattern::Valid,
                distinct: false,
            };
            let mut op = (case.prepare)(&params).unwrap();
            for i in 0..2 {
                assert_eq!(op.run(i), 100);
                op.check().unwrap();
            }
        }
    }
}
