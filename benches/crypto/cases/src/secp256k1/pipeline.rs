//! Matched N-verification cohorts: raw bytes are validated N times. Tuple
//! repetitions deliberately retain N physical input/output records, with no
//! signature/result cache. Every arithmetic, pipeline and placement candidate
//! uses the same fixture, shared constant-pool allocation and complete loop.
use super::*;

#[derive(Clone, Copy, Debug)]
enum Variant {
    Control,
    DecodeOnce,
    Pipeline,
    Jacobian,
    JacobianW8,
    PoolBaseline,
    PoolBorrowed,
}

#[cfg(test)]
const ALL_VARIANTS: &[Variant] = &[
    Variant::Control,
    Variant::DecodeOnce,
    Variant::Pipeline,
    Variant::Jacobian,
    Variant::JacobianW8,
    Variant::PoolBaseline,
    Variant::PoolBorrowed,
];

macro_rules! prepare_cohort {
    ($name:ident, $variant:ident, $tuple:literal) => {
        fn $name(params: &Params) -> Result<Box<dyn Operation>, String> {
            Ok(Box::new(HintCohort::new(
                params,
                Variant::$variant,
                $tuple,
            )?))
        }
    };
}
prepare_cohort!(control, Control, false);
prepare_cohort!(decode_once, DecodeOnce, false);
prepare_cohort!(pipeline, Pipeline, false);
prepare_cohort!(jacobian, Jacobian, false);
prepare_cohort!(jacobian_w8, JacobianW8, false);
prepare_cohort!(pool_baseline, PoolBaseline, false);
prepare_cohort!(pool_borrowed, PoolBorrowed, false);
prepare_cohort!(control_tuple, Control, true);
prepare_cohort!(decode_once_tuple, DecodeOnce, true);
prepare_cohort!(pipeline_tuple, Pipeline, true);
prepare_cohort!(jacobian_tuple, Jacobian, true);
prepare_cohort!(jacobian_w8_tuple, JacobianW8, true);
prepare_cohort!(pool_baseline_tuple, PoolBaseline, true);
prepare_cohort!(pool_borrowed_tuple, PoolBorrowed, true);

pub(super) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-cohort",
            description: "N ordinary native hinted checks; repeated key means distinct messages/signatures",
            prepare: control,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-decode-once",
            description: "N native hinted checks with decode-once scalar pipeline; no result cache",
            prepare: decode_once,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-pipeline",
            description: "N decode-once hinted checks with direct signed recoding scratch; no result cache",
            prepare: pipeline,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-jacobian-cohort",
            description: "N checked hinted verifications with public Jacobian accumulation; matched cohort storage",
            prepare: jacobian,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-jacobian-window8-cohort",
            description: "N public Jacobian hinted checks with shared width-eight G table; matched cohort storage",
            prepare: jacobian_w8,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-pool-baseline-cohort",
            description: "N native hinted controls retaining the same shared constant-pool allocation",
            prepare: pool_baseline,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-pool-borrowed-cohort",
            description: "N native hinted checks borrowing the shared public constant pool; matched cohort storage",
            prepare: pool_borrowed,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-tuple-repeat",
            description: "N full ordinary native hinted checks of one repeated raw tuple; one key regardless of distinct",
            prepare: control_tuple,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-decode-once-tuple-repeat",
            description: "N full decode-once checks of one repeated raw tuple; one key regardless of distinct",
            prepare: decode_once_tuple,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-pipeline-tuple-repeat",
            description: "N full direct-recoding checks of one repeated raw tuple; one key regardless of distinct",
            prepare: pipeline_tuple,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-jacobian-tuple-repeat",
            description: "N complete public Jacobian checks of one repeated raw tuple; one key regardless of distinct",
            prepare: jacobian_tuple,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-jacobian-window8-tuple-repeat",
            description: "N complete public Jacobian width-eight checks of one repeated raw tuple; one key regardless of distinct",
            prepare: jacobian_w8_tuple,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-pool-baseline-tuple-repeat",
            description: "N complete native hinted tuple controls with identical shared-pool storage",
            prepare: pool_baseline_tuple,
        },
        Case {
            id: "secp256k1.ecdsa.verify-native-hint-pool-borrowed-tuple-repeat",
            description: "N complete native hinted tuple checks borrowing shared public constants",
            prepare: pool_borrowed_tuple,
        },
    ]
}

struct HintRow {
    digest: [u8; 32],
    signature: [u8; 64],
    hint: [u8; 32],
    expected: bool,
}

struct HintCohort {
    variant: Variant,
    keys: Vec<secp::NativePreparedEcdsaPublicKey>,
    constants: Box<secp::NativeEcdsaVerificationConstants>,
    rows: Vec<HintRow>,
    outputs: Vec<Option<Result<bool, Error>>>,
}

impl HintCohort {
    fn new(params: &Params, variant: Variant, tuple_repeat: bool) -> Result<Self, String> {
        if params.batch == 0 || params.batch > 1024 {
            return Err("secp256k1 batch must be in 1..=1024".into());
        }
        let fixture_params = if tuple_repeat {
            Params {
                batch: 1,
                distinct: false,
                ..*params
            }
        } else {
            *params
        };
        let source = sources(&fixture_params)?;
        let key_count = if params.distinct && !tuple_repeat {
            params.batch
        } else {
            1
        };
        let keys = source
            .iter()
            .take(key_count)
            .map(|row| secp::NativePreparedEcdsaPublicKey::from_sec1(&row.key).unwrap())
            .collect();
        // Every arm allocates the same immutable public pool at the same point
        // in setup. Only PoolBorrowed reads it in the measured verifier. This
        // keeps key/row/output/allocator layout matched across all seven arms.
        let constants = Box::new(secp::NativeEcdsaVerificationConstants::new());
        let mut rows = Vec::with_capacity(params.batch);
        for index in 0..params.batch {
            let raw = &source[if tuple_repeat { 0 } else { index }];
            let hint = secp::Signature::from_bytes(&raw.signature)
                .unwrap()
                .inverse_hint()
                .to_bytes();
            let expected = valid_row(params.pattern, index);
            let mut digest = raw.digest;
            if !expected {
                digest[0] ^= 1;
            }
            rows.push(HintRow {
                digest,
                signature: raw.signature,
                hint,
                expected,
            });
        }
        Ok(Self {
            variant,
            keys,
            constants,
            rows,
            outputs: vec![None; params.batch],
        })
    }
}

impl Operation for HintCohort {
    fn operations_per_run(&self) -> usize {
        self.rows.len()
    }

    fn run(&mut self, _iteration: u64) -> u64 {
        let mut sum = 0u64;
        for (index, row) in self.rows.iter().enumerate() {
            let key = black_box(&self.keys[context_index(self.keys.len(), index)]);
            let digest = black_box(&row.digest);
            let signature = black_box(&row.signature);
            let hint = black_box(&row.hint);
            let verdict = match self.variant {
                Variant::Control | Variant::PoolBaseline => {
                    key.verify_prehash_with_hint(digest, signature, hint, POLICY)
                }
                Variant::DecodeOnce => {
                    key.verify_prehash_with_hint_decode_once(digest, signature, hint, POLICY)
                }
                Variant::Pipeline => {
                    key.verify_prehash_with_hint_pipeline(digest, signature, hint, POLICY)
                }
                Variant::Jacobian => {
                    key.verify_prehash_with_hint_jacobian(digest, signature, hint, POLICY)
                }
                Variant::JacobianW8 => {
                    key.verify_prehash_with_hint_jacobian_window8(digest, signature, hint, POLICY)
                }
                Variant::PoolBorrowed => key.verify_prehash_with_hint_and_constants(
                    digest,
                    signature,
                    hint,
                    POLICY,
                    black_box(&self.constants),
                ),
            };
            self.outputs[index] = Some(black_box(verdict));
            sum = sum.wrapping_add(checksum(verdict));
        }
        black_box(&self.outputs);
        sum
    }

    fn check(&mut self) -> Result<(), String> {
        for (index, row) in self.rows.iter().enumerate() {
            let actual = self.outputs[index]
                .ok_or_else(|| format!("hint cohort row {index} did not run"))?;
            if actual != Ok(row.expected) {
                return Err(format!(
                    "hint cohort row {index}: {actual:?}, expected {}",
                    row.expected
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
    fn topologies_are_distinct_and_repetitions_recheck_raw_bytes() {
        let params = Params {
            message_len: 256,
            batch: 100,
            seed: 919,
            pattern: Pattern::Valid,
            distinct: false,
        };
        for &variant in ALL_VARIANTS {
            for tuple_repeat in [false, true] {
                for distinct in [false, true] {
                    let mut op =
                        HintCohort::new(&Params { distinct, ..params }, variant, tuple_repeat)
                            .unwrap();
                    assert_eq!(op.operations_per_run(), 100);
                    assert_eq!(
                        op.keys.len(),
                        if distinct && !tuple_repeat { 100 } else { 1 }
                    );
                    assert_eq!(op.rows[0].signature == op.rows[1].signature, tuple_repeat);
                    assert_eq!(op.rows[0].digest == op.rows[1].digest, tuple_repeat);
                    assert!(op.check().is_err());
                    assert_eq!(op.run(0), 100);
                    op.check().unwrap();
                    // Alter one row after a successful run. A result cache or
                    // parse bypass would silently accept this wrong relation.
                    let saved = op.rows[99].hint;
                    let mut wrong_canonical_hint = [0; 32];
                    wrong_canonical_hint[31] = 1;
                    assert_ne!(saved, wrong_canonical_hint);
                    op.rows[99].hint = wrong_canonical_hint;
                    black_box(op.run(1));
                    assert_eq!(op.outputs[99], Some(Err(Error::InverseHint)));
                    assert!(op.check().is_err());
                    op.rows[99].hint = saved;
                    assert_eq!(op.run(2), 100);
                    op.check().unwrap();
                }
            }
        }
    }

    #[test]
    fn all_seven_variants_match_one_hundred_records_for_all_topologies_and_patterns() {
        for (tuple_repeat, distinct) in [(true, false), (false, false), (false, true)] {
            for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                let params = Params {
                    message_len: 256,
                    batch: 100,
                    seed: 919,
                    pattern,
                    distinct,
                };
                let mut operation =
                    HintCohort::new(&params, Variant::Control, tuple_repeat).unwrap();
                let key_address = operation.keys.as_ptr();
                let pool_address = &*operation.constants as *const _;
                let row_address = operation.rows.as_ptr();
                let output_address = operation.outputs.as_ptr();
                let expected = match pattern {
                    Pattern::Valid => 100,
                    Pattern::Invalid => 0,
                    Pattern::Mixed => 50,
                };
                for &variant in ALL_VARIANTS {
                    operation.variant = variant;
                    operation.outputs.fill(None);
                    assert_eq!(operation.operations_per_run(), 100);
                    assert_eq!(
                        operation.run(0),
                        expected,
                        "{variant:?} {pattern:?} tuple={tuple_repeat} distinct={distinct}"
                    );
                    operation.check().unwrap();
                    assert!(operation.outputs.iter().all(Option::is_some));
                    assert_eq!(operation.keys.as_ptr(), key_address);
                    assert_eq!(&*operation.constants as *const _, pool_address);
                    assert_eq!(operation.rows.as_ptr(), row_address);
                    assert_eq!(operation.outputs.as_ptr(), output_address);
                }
            }
        }
        let cases = cases();
        for (baseline, borrowed) in [
            (
                "secp256k1.ecdsa.verify-native-hint-pool-baseline-cohort",
                "secp256k1.ecdsa.verify-native-hint-pool-borrowed-cohort",
            ),
            (
                "secp256k1.ecdsa.verify-native-hint-pool-baseline-tuple-repeat",
                "secp256k1.ecdsa.verify-native-hint-pool-borrowed-tuple-repeat",
            ),
        ] {
            assert!(cases.iter().any(|case| case.id == baseline));
            assert!(cases.iter().any(|case| case.id == borrowed));
            assert_eq!(baseline.len(), borrowed.len());
        }
    }

    #[test]
    fn complete_cohorts_check_one_through_five_hundred_records() {
        for batch in [1, 8, 32, 100, 128, 500] {
            for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                for distinct in [false, true] {
                    for tuple_repeat in [false, true] {
                        let params = Params {
                            message_len: 256,
                            batch,
                            seed: 73,
                            pattern,
                            distinct,
                        };
                        let mut op =
                            HintCohort::new(&params, Variant::Pipeline, tuple_repeat).unwrap();
                        assert_eq!(op.operations_per_run(), batch);
                        let expected = match pattern {
                            Pattern::Valid => batch,
                            Pattern::Invalid => 0,
                            Pattern::Mixed => batch.div_ceil(2),
                        };
                        assert_eq!(op.run(0), expected as u64);
                        op.check().unwrap();
                        assert!(op.outputs.iter().all(Option::is_some));
                    }
                }
            }
        }
    }
}
