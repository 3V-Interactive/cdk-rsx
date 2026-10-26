//! Fresh independent equations; actual four-lane field/curve arithmetic.
use super::*;
use secp::{FreshEcdsaItem, FreshEcdsaSimdSchedule as Schedule};
const TILE: usize = 100;
macro_rules! prepare {
    ($name:ident,$schedule:ident,$full:literal) => {
        fn $name(p: &Params) -> Result<Box<dyn Operation>, String> {
            Ok(Box::new(Cohort::new(p, Schedule::$schedule, $full)?))
        }
    };
}
prepare!(fixed33, FixedQuartets, false);
prepare!(fixed65, FixedQuartets, true);
prepare!(dense33, DenseMixedAdds, false);
prepare!(dense65, DenseMixedAdds, true);
pub(super) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "secp256k1.ecdsa.fresh-simd4-fixed-g12-33",
            description: "fresh compressed keys/hints; SIMD128 radix26 curve arithmetic, fixed quartets, packed Q5/G12; allocation/drop timed",
            prepare: fixed33,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-simd4-fixed-g12-65",
            description: "fresh uncompressed keys/hints; SIMD128 radix26 curve arithmetic, fixed quartets, packed Q5/G12; allocation/drop timed",
            prepare: fixed65,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-simd4-dense-g12-33",
            description: "fresh compressed keys/hints; SIMD128 radix26 curve arithmetic, dense independent additions, packed Q5/G12; allocation/drop timed",
            prepare: dense33,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-simd4-dense-g12-65",
            description: "fresh uncompressed keys/hints; SIMD128 radix26 curve arithmetic, dense independent additions, packed Q5/G12; allocation/drop timed",
            prepare: dense65,
        },
    ]
}
#[inline(never)]
fn boxed_workspace() -> Box<secp::Simd4FreshEcdsaWorkspace<TILE>> {
    Box::new(Default::default())
}
struct Row {
    key: Vec<u8>,
    digest: [u8; 32],
    signature: [u8; 64],
    hint: [u8; 32],
    expected: bool,
}
struct Cohort {
    schedule: Schedule,
    rows: Vec<Row>,
    verdicts: Vec<bool>,
    outputs: Vec<Option<Result<bool, Error>>>,
}
impl Cohort {
    fn new(p: &Params, schedule: Schedule, full: bool) -> Result<Self, String> {
        if p.batch == 0 || p.batch > 500 {
            return Err("fresh SIMD cohorts require 1..500 records".into());
        }
        let rows = sources(p)?
            .into_iter()
            .map(|r| {
                let key = if full {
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
            schedule,
            rows,
            verdicts: vec![false; p.batch],
            outputs: vec![None; p.batch],
        })
    }
}
impl Operation for Cohort {
    fn operations_per_run(&self) -> usize {
        self.rows.len()
    }
    fn run(&mut self, _: u64) -> u64 {
        let mut sum = 0u64;
        let mut workspace = boxed_workspace();
        for (tile, rows) in self.rows.chunks(TILE).enumerate() {
            let empty = FreshEcdsaItem {
                public_key: &[],
                digest: &[],
                signature: &[],
                inverse_hint: &[],
            };
            let mut items = [empty; TILE];
            for (item, row) in items.iter_mut().zip(rows) {
                let row = black_box(row);
                *item = FreshEcdsaItem {
                    public_key: &row.key,
                    digest: &row.digest,
                    signature: &row.signature,
                    inverse_hint: &row.hint,
                };
            }
            let offset = tile * TILE;
            let out = &mut self.verdicts[offset..offset + rows.len()];
            let result = secp::verify_fresh_simd4_batch_prehash_with_hints(
                black_box(&items[..rows.len()]),
                POLICY,
                &mut workspace,
                black_box(out),
                self.schedule,
            );
            black_box(&result);
            for (index, &valid) in out.iter().enumerate() {
                let verdict = result.map(|_| valid).map_err(|e| e.error);
                self.outputs[offset + index] = Some(black_box(verdict));
                sum = sum.wrapping_add(checksum(verdict));
            }
        }
        drop(workspace);
        black_box(&self.outputs);
        black_box(&self.verdicts);
        sum
    }
    fn check(&mut self) -> Result<(), String> {
        for (index, row) in self.rows.iter().enumerate() {
            if self.outputs[index] != Some(Ok(row.expected)) {
                return Err(format!(
                    "SIMD row {index}: {:?}, expected {}",
                    self.outputs[index], row.expected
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
    fn simd_cases_all_hundred_fresh_rows_patterns_and_two_runs() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            for distinct in [false, true] {
                for case in cases() {
                    let p = Params {
                        message_len: 256,
                        batch: 100,
                        seed: 811,
                        pattern,
                        distinct,
                    };
                    let mut op = (case.prepare)(&p).unwrap();
                    assert_eq!(op.operations_per_run(), 100);
                    assert!(op.check().is_err());
                    op.run(0);
                    op.check().unwrap_or_else(|e| panic!("{}: {e}", case.id));
                    op.run(1);
                    op.check().unwrap_or_else(|e| panic!("{}: {e}", case.id));
                }
            }
        }
    }
    #[test]
    fn simd_cases_actual_capacities_and_tiles() {
        for batch in [1, 8, 32, 100, 128, 500] {
            for schedule in [Schedule::FixedQuartets, Schedule::DenseMixedAdds] {
                let p = Params {
                    message_len: 256,
                    batch,
                    seed: 911,
                    pattern: Pattern::Mixed,
                    distinct: true,
                };
                let mut op = Cohort::new(&p, schedule, true).unwrap();
                assert_eq!(op.operations_per_run(), batch);
                assert_eq!(op.run(0), batch.div_ceil(2) as u64);
                op.check().unwrap();
            }
        }
    }
}
