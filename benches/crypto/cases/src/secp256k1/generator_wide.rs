//! Fresh raw-input ordinary ECDSA cohorts, varying only the fixed G window.
use super::*;
use secp::{FreshEcdsaGeneratorWindow as Window, FreshEcdsaItem};
const TILE: usize = 100;

macro_rules! prepare {
    ($name:ident,$window:ident,$full:literal) => {
        fn $name(params: &Params) -> Result<Box<dyn Operation>, String> {
            Ok(Box::new(Cohort::new(params, Window::$window, $full)?))
        }
    };
}
prepare!(w8_33, Window8, false);
prepare!(w8_65, Window8, true);
prepare!(w10_33, Window10, false);
prepare!(w10_65, Window10, true);
prepare!(w12_33, Window12, false);
prepare!(w12_65, Window12, true);
#[cfg(feature = "generator-window14")]
prepare!(w14_33, Window14, false);
#[cfg(feature = "generator-window14")]
prepare!(w14_65, Window14, true);

pub(super) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "secp256k1.ecdsa.fresh-packed-gwindow8-33",
            description: "fresh compressed keys; packed in-call Q5 factory; interleaved G8/i16 control",
            prepare: w8_33,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-packed-gwindow8-65",
            description: "fresh uncompressed keys; packed in-call Q5 factory; interleaved G8/i16 control",
            prepare: w8_65,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-packed-gwindow10-33",
            description: "fresh compressed keys; packed in-call Q5 factory; fixed public G10 prefix",
            prepare: w10_33,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-packed-gwindow10-65",
            description: "fresh uncompressed keys; packed in-call Q5 factory; fixed public G10 prefix",
            prepare: w10_65,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-packed-gwindow12-33",
            description: "fresh compressed keys; packed in-call Q5 factory; fixed public G12 prefix",
            prepare: w12_33,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-packed-gwindow12-65",
            description: "fresh uncompressed keys; packed in-call Q5 factory; fixed public G12 prefix",
            prepare: w12_65,
        },
        #[cfg(feature = "generator-window14")]
        Case {
            id: "secp256k1.ecdsa.fresh-packed-gwindow14-33",
            description: "fresh compressed keys; packed in-call Q5 factory; fixed public G14 prefix",
            prepare: w14_33,
        },
        #[cfg(feature = "generator-window14")]
        Case {
            id: "secp256k1.ecdsa.fresh-packed-gwindow14-65",
            description: "fresh uncompressed keys; packed in-call Q5 factory; fixed public G14 prefix",
            prepare: w14_65,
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
struct Cohort {
    window: Window,
    rows: Vec<Row>,
    workspace: Box<secp::GeneratorWideFreshEcdsaWorkspace<TILE>>,
    verdicts: Vec<bool>,
    outputs: Vec<Option<Result<bool, Error>>>,
}
impl Cohort {
    fn new(p: &Params, window: Window, full: bool) -> Result<Self, String> {
        if p.batch == 0 || p.batch > 500 {
            return Err("fresh wide-G cohorts require1..500 records".into());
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
            window,
            rows,
            workspace: Box::new(Default::default()),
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
            let result = secp::verify_fresh_packed_batch_prehash_with_hints_gwindow(
                black_box(&items[..rows.len()]),
                POLICY,
                &mut self.workspace,
                black_box(out),
                self.window,
            );
            black_box(&result);
            for (index, &valid) in out.iter().enumerate() {
                let verdict = result.map(|_| valid).map_err(|e| e.error);
                self.outputs[offset + index] = Some(black_box(verdict));
                sum = sum.wrapping_add(checksum(verdict));
            }
        }
        black_box(&self.outputs);
        black_box(&self.verdicts);
        sum
    }
    fn check(&mut self) -> Result<(), String> {
        for (index, row) in self.rows.iter().enumerate() {
            if self.outputs[index] != Some(Ok(row.expected)) {
                return Err(format!(
                    "wide-G row{index}: {:?}, expected{}",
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
    fn every_wide_g_case_consumes_fresh_hundred_rows_all_patterns() {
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
                    op.check().unwrap_or_else(|e| panic!("{}:{e}", case.id));
                }
            }
        }
    }
    #[test]
    fn wide_g_tiles_execute_every_row_at_actual_group_sizes() {
        for batch in [1, 8, 32, 128, 500] {
            let p = Params {
                message_len: 256,
                batch,
                seed: 911,
                pattern: Pattern::Mixed,
                distinct: true,
            };
            for window in [
                Window::Window8,
                Window::Window10,
                Window::Window12,
                #[cfg(feature = "generator-window14")]
                Window::Window14,
            ] {
                let mut op = Cohort::new(&p, window, true).unwrap();
                assert_eq!(op.operations_per_run(), batch);
                assert_eq!(op.run(0), batch.div_ceil(2) as u64);
                op.check().unwrap();
            }
        }
    }
}
