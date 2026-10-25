//! Incoming raw SEC1/digest/signature/hint cohorts. No prepared key is staged.
//! Empty, input-independent caller scratch may be allocated during setup; every
//! key parse, table build, field inverse and equation runs in Operation::run.
use super::{Case, Error, Operation, POLICY, Params, black_box, secp};

const TILE: usize = 100;
#[derive(Clone, Copy)]
enum Variant {
    DirectProjective,
    PerKeyWindow8,
    BatchNative,
    BatchJacobian,
    BatchWindow8,
}

macro_rules! prepare_case {
    ($name:ident, $variant:ident, $uncompressed:expr) => {
        fn $name(params: &Params) -> Result<Box<dyn Operation>, String> {
            Ok(Box::new(FreshCohort::new(
                params,
                Variant::$variant,
                $uncompressed,
            )?))
        }
    };
}
prepare_case!(direct33, DirectProjective, false);
prepare_case!(direct65, DirectProjective, true);
prepare_case!(per_key33, PerKeyWindow8, false);
prepare_case!(per_key65, PerKeyWindow8, true);
prepare_case!(batch_native33, BatchNative, false);
prepare_case!(batch_native65, BatchNative, true);
prepare_case!(batch_jacobian33, BatchJacobian, false);
prepare_case!(batch_jacobian65, BatchJacobian, true);
prepare_case!(batch_window8_33, BatchWindow8, false);
prepare_case!(batch_window8_65, BatchWindow8, true);

/// Proposed cases: the root registry owner explicitly registers these after
/// integration. Every group performs exactly Params::batch fresh verifications.
pub(crate) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-projective-33",
            description: "incoming compressed SEC1 keys; complete direct projective Q tables without affine normalization",
            prepare: direct33,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-projective-65",
            description: "incoming uncompressed SEC1 keys; complete direct projective Q tables without affine normalization",
            prepare: direct65,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-per-key-window8-33",
            description: "parse each incoming compressed key and prepare its native table in-call; public Jacobian/window8",
            prepare: per_key33,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-per-key-window8-65",
            description: "parse each incoming uncompressed key and prepare its native table in-call; public Jacobian/window8",
            prepare: per_key65,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-batch-tables-native-33",
            description: "incoming compressed keys; one field inverse for every 100 fresh Q tables, native equation control",
            prepare: batch_native33,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-batch-tables-native-65",
            description: "incoming uncompressed keys; one field inverse for every 100 fresh Q tables, native equation control",
            prepare: batch_native65,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-batch-tables-jacobian-33",
            description: "incoming compressed keys; one field inverse for every 100 fresh Q tables, public Jacobian equations",
            prepare: batch_jacobian33,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-batch-tables-jacobian-65",
            description: "incoming uncompressed keys; one field inverse for every 100 fresh Q tables, public Jacobian equations",
            prepare: batch_jacobian65,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-batch-tables-window8-33",
            description: "incoming compressed keys; one field inverse for every 100 fresh Q tables, public Jacobian/window8",
            prepare: batch_window8_33,
        },
        Case {
            id: "secp256k1.ecdsa.verify-fresh-hint-batch-tables-window8-65",
            description: "incoming uncompressed keys; one field inverse for every 100 fresh Q tables, public Jacobian/window8",
            prepare: batch_window8_65,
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
struct FreshCohort {
    variant: Variant,
    rows: Vec<Row>,
    workspace: Option<Box<secp::FreshEcdsaWorkspace<TILE>>>,
    outputs: Vec<Option<Result<bool, Error>>>,
    verdicts: Vec<bool>,
}

impl FreshCohort {
    fn new(params: &Params, variant: Variant, uncompressed: bool) -> Result<Self, String> {
        if params.batch == 0 || params.batch > 500 {
            return Err("fresh cohorts require 1..500 records".into());
        }
        let rows = super::sources(params)?
            .into_iter()
            .map(|source| {
                let key = if uncompressed {
                    secp::EcdsaPublicKey::from_sec1(&source.key)
                        .unwrap()
                        .to_uncompressed()
                        .to_vec()
                } else {
                    source.key.to_vec()
                };
                let hint = secp::Signature::from_bytes(&source.signature)
                    .unwrap()
                    .inverse_hint()
                    .to_bytes();
                let mut digest = source.digest;
                if !source.expected {
                    digest[0] ^= 1;
                }
                Row {
                    key,
                    digest,
                    signature: source.signature,
                    hint,
                    expected: source.expected,
                }
            })
            .collect();
        let batched = matches!(
            variant,
            Variant::BatchNative | Variant::BatchJacobian | Variant::BatchWindow8
        );
        Ok(Self {
            variant,
            rows,
            workspace: if batched {
                Some(Box::new(secp::FreshEcdsaWorkspace::default()))
            } else {
                None
            },
            outputs: vec![None; params.batch],
            verdicts: if batched {
                vec![false; params.batch]
            } else {
                Vec::new()
            },
        })
    }
}

impl Operation for FreshCohort {
    fn operations_per_run(&self) -> usize {
        self.rows.len()
    }
    fn run(&mut self, _: u64) -> u64 {
        let mut sum = 0u64;
        if let Some(workspace) = &mut self.workspace {
            let arithmetic = match self.variant {
                Variant::BatchNative => secp::FreshEcdsaArithmetic::Native,
                Variant::BatchJacobian => secp::FreshEcdsaArithmetic::Jacobian,
                _ => secp::FreshEcdsaArithmetic::JacobianWindow8,
            };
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
                let result = secp::verify_fresh_batch_prehash_with_hints(
                    black_box(&items[..rows.len()]),
                    POLICY,
                    workspace,
                    verdicts,
                    arithmetic,
                );
                black_box(&result);
                for (index, &valid) in black_box(verdicts).iter().enumerate() {
                    let verdict = result.map(|_| valid).map_err(|error| error.error);
                    self.outputs[offset + index] = Some(black_box(verdict));
                    sum = sum.wrapping_add(super::checksum(verdict));
                }
            }
        } else {
            for (index, row) in self.rows.iter().enumerate() {
                let row = black_box(row);
                let verdict = match self.variant {
                    Variant::DirectProjective => secp::verify_prehash_with_hint(
                        &row.key,
                        &row.digest,
                        &row.signature,
                        &row.hint,
                        POLICY,
                    ),
                    Variant::PerKeyWindow8 => {
                        secp::NativePreparedEcdsaPublicKey::from_sec1(&row.key).and_then(|key| {
                            key.verify_prehash_with_hint_jacobian_window8(
                                &row.digest,
                                &row.signature,
                                &row.hint,
                                POLICY,
                            )
                        })
                    }
                    _ => unreachable!(),
                };
                self.outputs[index] = Some(black_box(verdict));
                sum = sum.wrapping_add(super::checksum(verdict));
            }
        }
        black_box(&self.outputs);
        sum
    }
    fn check(&mut self) -> Result<(), String> {
        for (index, row) in self.rows.iter().enumerate() {
            if self.outputs[index] != Some(Ok(row.expected)) {
                return Err(format!(
                    "fresh row {index}: {:?}; expected {}",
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
    use cdk_rsx_crypto_bench_api::Pattern;
    #[test]
    fn all_candidates_prepare_and_verify_hundred_raw_records_every_run() {
        for distinct in [false, true] {
            for case in cases() {
                let params = Params {
                    message_len: 256,
                    batch: 100,
                    seed: 291,
                    pattern: Pattern::Mixed,
                    distinct,
                };
                let mut operation = (case.prepare)(&params).unwrap();
                assert_eq!(operation.operations_per_run(), 100);
                for iteration in 0..2 {
                    assert_eq!(operation.run(iteration), 50, "{}", case.id);
                    operation.check().unwrap();
                }
            }
        }
    }
    #[test]
    fn five_hundred_records_use_five_honest_tiles_and_one_group() {
        let params = Params {
            message_len: 32,
            batch: 500,
            seed: 212,
            pattern: Pattern::Mixed,
            distinct: true,
        };
        let mut operation = FreshCohort::new(&params, Variant::BatchWindow8, false).unwrap();
        assert_eq!(operation.operations_per_run(), 500);
        assert_eq!(operation.run(0), 250);
        operation.check().unwrap();
    }
}
