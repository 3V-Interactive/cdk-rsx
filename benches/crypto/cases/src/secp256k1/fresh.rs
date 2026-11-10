//! Every row starts with raw SEC1/digest/signature/inverse-hint bytes. There are
//! no validated/prepared keys or equations retained by the staged fixture.
//! Native Q preparation and all client input checks belong to the timed call.
use super::*;

#[derive(Clone, Copy, Debug)]
enum Variant {
    DirectControl,
    DirectDecodeOnce,
    NativeControl,
    NativePipeline,
    JacobianControl,
    JacobianPipeline,
    Window8Control,
    Window8Pipeline,
}

#[cfg(test)]
const VARIANTS: &[Variant] = &[
    Variant::DirectControl,
    Variant::DirectDecodeOnce,
    Variant::NativeControl,
    Variant::NativePipeline,
    Variant::JacobianControl,
    Variant::JacobianPipeline,
    Variant::Window8Control,
    Variant::Window8Pipeline,
];

macro_rules! fixture {
    ($name:ident, $variant:ident, $key_bytes:literal) => {
        fn $name(params: &Params) -> Result<Box<dyn Operation>, String> {
            Ok(Box::new(FreshCohort::<$key_bytes>::new(
                params,
                Variant::$variant,
            )?))
        }
    };
}
fixture!(direct_control, DirectControl, 33);
fixture!(direct_decode_once, DirectDecodeOnce, 33);
fixture!(native_control, NativeControl, 33);
fixture!(native_pipeline, NativePipeline, 33);
fixture!(jacobian_control, JacobianControl, 33);
fixture!(jacobian_pipeline, JacobianPipeline, 33);
fixture!(window8_control, Window8Control, 33);
fixture!(window8_pipeline, Window8Pipeline, 33);
fixture!(direct_uncompressed, DirectControl, 65);
fixture!(jacobian_uncompressed, JacobianControl, 65);
fixture!(jacobian_pipeline_uncompressed, JacobianPipeline, 65);
fixture!(window8_uncompressed, Window8Control, 65);
fixture!(window8_pipeline_uncompressed, Window8Pipeline, 65);

pub(super) fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "secp256k1.ecdsa.fresh-hint-direct",
            description: "N raw SEC1/digest/signature/hint checks including key parse; ordinary direct control",
            prepare: direct_control,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-direct-decode-once",
            description: "N raw keyed checks including point parse and one scalar decoding pass; no prepared cache",
            prepare: direct_decode_once,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-native",
            description: "N raw keyed checks including key parse and native table construction at use; ordinary control",
            prepare: native_control,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-native-pipeline",
            description: "N fresh native table checks with one checked scalar pass and signed direct recoding",
            prepare: native_pipeline,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-jacobian",
            description: "N fresh native table checks using public Jacobian accumulation; ordinary scalar control",
            prepare: jacobian_control,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-jacobian-pipeline",
            description: "N fresh native table checks combining checked decode-once, direct recoding and public Jacobian",
            prepare: jacobian_pipeline,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-window8",
            description: "N fresh native table checks with public Jacobian and shared G window8; scalar control",
            prepare: window8_control,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-window8-pipeline",
            description: "N fresh native table checks combining checked decode-once, signed direct Q digits and shared G window8",
            prepare: window8_pipeline,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-direct.uncompressed",
            description: "N raw 65-byte SEC1/digest/signature/hint checks including full key validation; direct control",
            prepare: direct_uncompressed,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-jacobian.uncompressed",
            description: "N fresh 65-byte SEC1 key parses and table constructions with public Jacobian; scalar control",
            prepare: jacobian_uncompressed,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-jacobian-pipeline.uncompressed",
            description: "N fresh 65-byte SEC1 parses, table constructions and decode-once/direct-recoding Jacobian checks",
            prepare: jacobian_pipeline_uncompressed,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-window8.uncompressed",
            description: "N fresh 65-byte SEC1 parses and native tables with public Jacobian/shared G window8; scalar control",
            prepare: window8_uncompressed,
        },
        Case {
            id: "secp256k1.ecdsa.fresh-hint-window8-pipeline.uncompressed",
            description: "N fresh 65-byte SEC1 parses, native tables and combined decode-once/direct-Q-recoding G-window8 checks",
            prepare: window8_pipeline_uncompressed,
        },
    ]
}

struct RawRow<const KEY_BYTES: usize> {
    public: [u8; KEY_BYTES],
    digest: [u8; 32],
    signature: [u8; 64],
    hint: [u8; 32],
    expected: bool,
}

struct FreshCohort<const KEY_BYTES: usize> {
    variant: Variant,
    rows: Vec<RawRow<KEY_BYTES>>,
    outputs: Vec<Option<Result<bool, Error>>>,
}

impl<const KEY_BYTES: usize> FreshCohort<KEY_BYTES> {
    fn new(params: &Params, variant: Variant) -> Result<Self, String> {
        let source = sources(params)?;
        let rows = source
            .into_iter()
            .map(|raw| {
                let mut public = [0; KEY_BYTES];
                match KEY_BYTES {
                    33 => public.copy_from_slice(&raw.key),
                    65 => public.copy_from_slice(
                        &secp::EcdsaPublicKey::from_sec1(&raw.key)
                            .unwrap()
                            .to_uncompressed(),
                    ),
                    _ => unreachable!("fixture only instantiates SEC1 sizes"),
                }
                let hint = secp::Signature::from_bytes(&raw.signature)
                    .unwrap()
                    .inverse_hint()
                    .to_bytes();
                let mut digest = raw.digest;
                if !raw.expected {
                    digest[0] ^= 1;
                }
                RawRow {
                    public,
                    digest,
                    signature: raw.signature,
                    hint,
                    expected: raw.expected,
                }
            })
            .collect();
        Ok(Self {
            variant,
            rows,
            outputs: vec![None; params.batch],
        })
    }
}

impl<const KEY_BYTES: usize> Operation for FreshCohort<KEY_BYTES> {
    fn operations_per_run(&self) -> usize {
        self.rows.len()
    }

    fn run(&mut self, _iteration: u64) -> u64 {
        let mut sum = 0u64;
        for (index, row) in self.rows.iter().enumerate() {
            let public = black_box(&row.public);
            let digest = black_box(&row.digest);
            let signature = black_box(&row.signature);
            let hint = black_box(&row.hint);
            let verdict = match self.variant {
                Variant::DirectControl => {
                    secp::verify_prehash_with_hint(public, digest, signature, hint, POLICY)
                }
                Variant::DirectDecodeOnce => secp::verify_prehash_with_hint_fresh_decode_once(
                    public, digest, signature, hint, POLICY,
                ),
                Variant::NativeControl => secp::NativePreparedEcdsaPublicKey::from_sec1(public)
                    .and_then(|key| key.verify_prehash_with_hint(digest, signature, hint, POLICY)),
                Variant::NativePipeline => secp::verify_prehash_with_hint_fresh_native_pipeline(
                    public, digest, signature, hint, POLICY,
                ),
                Variant::JacobianControl => secp::NativePreparedEcdsaPublicKey::from_sec1(public)
                    .and_then(|key| {
                        key.verify_prehash_with_hint_jacobian(digest, signature, hint, POLICY)
                    }),
                Variant::JacobianPipeline => {
                    secp::verify_prehash_with_hint_fresh_jacobian_pipeline(
                        public, digest, signature, hint, POLICY,
                    )
                }
                Variant::Window8Control => secp::NativePreparedEcdsaPublicKey::from_sec1(public)
                    .and_then(|key| {
                        key.verify_prehash_with_hint_jacobian_window8(
                            digest, signature, hint, POLICY,
                        )
                    }),
                Variant::Window8Pipeline => {
                    secp::verify_prehash_with_hint_fresh_jacobian_window8_pipeline(
                        public, digest, signature, hint, POLICY,
                    )
                }
            };
            self.outputs[index] = Some(black_box(verdict));
            sum = sum.wrapping_add(checksum(verdict));
        }
        black_box(&self.outputs);
        sum
    }

    fn check(&mut self) -> Result<(), String> {
        for (index, row) in self.rows.iter().enumerate() {
            let actual =
                self.outputs[index].ok_or_else(|| format!("fresh hint row {index} did not run"))?;
            if actual != Ok(row.expected) {
                return Err(format!(
                    "fresh hint row {index}: {actual:?}, expected {}",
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
    fn hundred_fresh_keys_and_signatures_are_checked_for_every_variant_and_pattern() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            for distinct in [false, true] {
                let params = Params {
                    message_len: 256,
                    batch: 100,
                    seed: 311,
                    pattern,
                    distinct,
                };
                for &variant in VARIANTS {
                    let mut op = FreshCohort::<33>::new(&params, variant).unwrap();
                    assert_eq!(op.operations_per_run(), 100);
                    assert!(op.check().is_err());
                    let keys: std::collections::BTreeSet<_> =
                        op.rows.iter().map(|r| r.public).collect();
                    let sigs: std::collections::BTreeSet<_> =
                        op.rows.iter().map(|r| r.signature).collect();
                    assert_eq!(keys.len(), if distinct { 100 } else { 1 });
                    assert_eq!(sigs.len(), 100);
                    let expected = match pattern {
                        Pattern::Valid => 100,
                        Pattern::Invalid => 0,
                        Pattern::Mixed => 50,
                    };
                    assert_eq!(op.run(0), expected);
                    op.check().unwrap();
                    assert!(op.outputs.iter().all(Option::is_some));
                }
            }
        }
    }

    #[test]
    fn fresh_input_bytes_are_revalidated_after_success_with_no_cache() {
        let params = Params {
            message_len: 256,
            batch: 100,
            seed: 419,
            pattern: Pattern::Valid,
            distinct: true,
        };
        for &variant in VARIANTS {
            let mut op = FreshCohort::<33>::new(&params, variant).unwrap();
            assert_eq!(op.run(0), 100);
            op.check().unwrap();
            let saved = op.rows[99].public;
            op.rows[99].public = [0; 33];
            black_box(op.run(1));
            assert_eq!(op.outputs[99], Some(Err(Error::PublicKey)));
            assert!(op.check().is_err());
            op.rows[99].public = saved;
            let saved = op.rows[99].hint;
            let mut wrong = [0; 32];
            wrong[31] = 1;
            assert_ne!(saved, wrong);
            op.rows[99].hint = wrong;
            black_box(op.run(2));
            assert_eq!(op.outputs[99], Some(Err(Error::InverseHint)));
            assert!(op.check().is_err());
            op.rows[99].hint = saved;
            assert_eq!(op.run(3), 100);
            op.check().unwrap();
        }
    }

    #[test]
    fn fresh_pipeline_cohorts_cover_one_through_five_hundred_verifications() {
        for batch in [1, 8, 32, 128, 500] {
            let params = Params {
                message_len: 256,
                batch,
                seed: 751,
                pattern: Pattern::Mixed,
                distinct: true,
            };
            for variant in [
                Variant::DirectControl,
                Variant::JacobianPipeline,
                Variant::Window8Pipeline,
            ] {
                let mut op = FreshCohort::<33>::new(&params, variant).unwrap();
                assert_eq!(op.operations_per_run(), batch);
                assert_eq!(op.run(0), batch.div_ceil(2) as u64);
                op.check().unwrap();
            }
        }
    }

    #[test]
    fn fresh_jacobian_controls_compare_both_sec1_encodings_for_the_same_hundred_equations() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            let params = Params {
                message_len: 256,
                batch: 100,
                seed: 937,
                pattern,
                distinct: true,
            };
            for variant in [
                Variant::JacobianControl,
                Variant::JacobianPipeline,
                Variant::Window8Control,
                Variant::Window8Pipeline,
            ] {
                let mut compressed = FreshCohort::<33>::new(&params, variant).unwrap();
                let mut uncompressed = FreshCohort::<65>::new(&params, variant).unwrap();
                assert_eq!(compressed.operations_per_run(), 100);
                assert_eq!(uncompressed.operations_per_run(), 100);
                for (a, b) in compressed.rows.iter().zip(&uncompressed.rows) {
                    assert_eq!(a.digest, b.digest);
                    assert_eq!(a.signature, b.signature);
                    assert_eq!(a.hint, b.hint);
                    assert_eq!(
                        secp::EcdsaPublicKey::from_sec1(&a.public)
                            .unwrap()
                            .to_uncompressed(),
                        b.public
                    );
                }
                assert_eq!(compressed.run(0), uncompressed.run(0));
                compressed.check().unwrap();
                uncompressed.check().unwrap();
                assert_eq!(compressed.outputs, uncompressed.outputs);
            }
        }
    }
}
