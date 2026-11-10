//! Prototype weighted aggregate controls over deterministic synthetic fixtures.
//! Raw bytes are staged; every measured call parses all keys/signatures afresh.
//! Coefficients use the complete transcript deterministically for replication.
//! This fixture does not claim fresh IC entropy or implement HSS-rand.
//! Every case builds the same per-run borrowed-descriptor Vec inside the timer;
//! MSM backing and output Vecs are allocated directly during separate setup.
use batch::ecdsa_explicit::{self as explicit, LowSPolicy};
use batch::msm::{Algorithm, ProjectivePoint, Term, Window};
use cdk_rsx_crypto_batch as batch;
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_secp256k1::{self as secp, experimental::ExplicitRSignature};
use core::hint::black_box;
use std::{boxed::Box, format, string::String, vec, vec::Vec};

#[derive(Clone, Copy, Debug)]
enum Family {
    Bip340,
    ExplicitR,
}
#[derive(Clone, Copy, Debug)]
enum Mode {
    Aggregate(Algorithm),
    Fallback(Algorithm),
    Individual,
}

struct Row {
    key: [u8; 33],
    message: Vec<u8>,
    digest: [u8; 32],
    signature: [u8; 65],
    expected: bool,
}
#[derive(Clone, Copy, Debug)]
enum Outcome {
    BipAggregate(Result<bool, batch::Error>),
    ExplicitAggregate(Result<bool, explicit::Error>),
    BipFallback(Result<batch::BatchReport, batch::Error>),
    ExplicitFallback(Result<batch::BatchReport, explicit::Error>),
    Individual(Option<secp::Error>),
}
struct Grouped {
    family: Family,
    mode: Mode,
    rows: Vec<Row>,
    terms: Vec<Term>,
    encodings: Vec<batch::msm::EncodedScalar>,
    buckets: Vec<ProjectivePoint>,
    jacobian_buckets: Vec<batch::msm::PublicMsmPoint>,
    verdicts: Vec<bool>,
    outcome: Option<Outcome>,
}

fn expected(pattern: Pattern, i: usize) -> bool {
    match pattern {
        Pattern::Valid => true,
        Pattern::Invalid => false,
        Pattern::Mixed => i % 2 == 0,
    }
}
fn fresh_single(family: Family, row: &Row) -> Result<bool, secp::Error> {
    match family {
        Family::Bip340 => secp::schnorr_verify(&row.key[..32], &row.message, &row.signature[..64]),
        Family::ExplicitR => ExplicitRSignature::from_bytes(&row.signature)?.verify_prehash(
            &row.key,
            &row.digest,
            secp::LowSPolicy::RequireLowS,
        ),
    }
}
fn source(params: &Params, family: Family) -> Result<Vec<Row>, String> {
    if params.batch == 0 || params.batch > batch::MAX_BATCH {
        return Err("weighted batch must be1..=500".into());
    }
    let total = params
        .message_len
        .checked_mul(params.batch)
        .ok_or("weighted batch message bound overflow")?;
    if params.message_len > batch::MAX_MESSAGE_BYTES || total > batch::MAX_TOTAL_MESSAGE_BYTES {
        return Err("weighted batch messages exceed1MiB each or16MiB total".into());
    }
    let mut rows = Vec::with_capacity(params.batch);
    for index in 0..params.batch {
        // Match the existing secp adapter's public synthetic key/message recipe.
        // 'distinct' controls signer count; every row has its indexed message.
        let key_index = if params.distinct { index as u64 } else { 0 };
        let mut seed = [0; 24];
        seed[..8].copy_from_slice(&params.seed.to_be_bytes());
        seed[8..16].copy_from_slice(&key_index.to_be_bytes());
        let mut secret = None;
        for attempt in 0..16u8 {
            seed[23] = attempt;
            let candidate = secp::sha256(&seed);
            if secp::EcdsaSigningKey::from_bytes(&candidate).is_ok() {
                secret = Some(candidate);
                break;
            }
        }
        let secret =
            secret.ok_or("synthetic hash seed did not produce a nonzero signing scalar")?;
        let mut message = vec![0; params.message_len];
        let mut salt_input = [0; 16];
        salt_input[..8].copy_from_slice(&params.seed.to_be_bytes());
        salt_input[8..].copy_from_slice(&(index as u64).to_be_bytes());
        let salt = secp::sha256(&salt_input);
        for (i, byte) in message.iter_mut().enumerate() {
            *byte = salt[i % 32].wrapping_add(i as u8);
        }
        let mut digest = secp::sha256(&message);
        let mut key = [0; 33];
        let mut signature = [0; 65];
        match family {
            Family::Bip340 => {
                key[..32].copy_from_slice(
                    &secp::schnorr_public_key(&secret)
                        .map_err(|e| format!("BIP fixture key: {e}"))?,
                );
                let aux = secp::sha256(&salt);
                signature[..64].copy_from_slice(
                    &secp::schnorr_sign(&secret, &message, &aux)
                        .map_err(|e| format!("BIP fixture sign: {e}"))?,
                );
            }
            Family::ExplicitR => {
                key = secp::public_key(&secret).map_err(|e| format!("ECDSA fixture key: {e}"))?;
                let compact = secp::sign_prehash(&secret, &digest)
                    .map_err(|e| format!("ECDSA fixture sign: {e}"))?;
                signature = ExplicitRSignature::from_standard(
                    &key,
                    &digest,
                    &compact,
                    secp::LowSPolicy::RequireLowS,
                )
                .map_err(|e| format!("explicit-R fixture conversion: {e}"))?
                .to_bytes();
            }
        }
        let valid = expected(params.pattern, index);
        if !valid {
            match family {
                Family::Bip340 if !message.is_empty() => message[0] ^= 1,
                Family::Bip340 => {
                    // Preserve empty-message length and canonical s<n. Lower a
                    // nonzero final byte to0, or change0 to1. With n ending0x41
                    // both branches stay below n and change the scalar.
                    signature[63] = u8::from(signature[63] == 0);
                }
                Family::ExplicitR => digest[0] ^= 1,
            }
        }
        let row = Row {
            key,
            message,
            digest,
            signature,
            expected: valid,
        };
        // Fixture qualification stores only raw bytes and an exact verdict.
        // No validated point, signature object or public table is retained.
        if fresh_single(family, &row) != Ok(valid) {
            return Err(format!("weighted fixture reference mismatch at row{index}"));
        }
        rows.push(row);
    }
    Ok(rows)
}

fn setup(params: &Params, family: Family, mode: Mode) -> Result<Grouped, String> {
    let rows = source(params, family)?;
    let (terms, buckets) = match mode {
        Mode::Individual => (0, 0),
        Mode::Aggregate(algorithm) | Mode::Fallback(algorithm) => (
            2 * rows.len() + 1,
            if algorithm.uses_jacobian() {
                0
            } else {
                algorithm.buckets()
            },
        ),
    };
    let encoding_count = match mode {
        Mode::Individual => 0,
        Mode::Aggregate(algorithm) | Mode::Fallback(algorithm) => algorithm.encodings(terms),
    };
    let jacobian_count = match mode {
        Mode::Aggregate(a) | Mode::Fallback(a) if a.uses_jacobian() => a.buckets(),
        _ => 0,
    };
    Ok(Grouped {
        family,
        mode,
        rows,
        terms: vec![Term::ZERO; terms],
        encodings: vec![[0; batch::msm::ENCODING_BYTES]; encoding_count],
        buckets: vec![ProjectivePoint::IDENTITY; buckets],
        jacobian_buckets: vec![batch::msm::PublicMsmPoint::IDENTITY; jacobian_count],
        verdicts: vec![false; params.batch],
        outcome: None,
    })
}
fn report_checksum(report: batch::BatchReport) -> u64 {
    (report.aggregate_accepted as u64)
        ^ (report.aggregate_attempts as u64).rotate_left(7)
        ^ (report.individual_checks as u64).rotate_left(19)
        ^ (report.invalid as u64).rotate_left(37)
}
impl Operation for Grouped {
    fn operations_per_run(&self) -> usize {
        self.rows.len()
    }
    fn run(&mut self, iteration: u64) -> u64 {
        let mut checksum = iteration;
        let mut workspace = batch::Workspace {
            terms: &mut self.terms,
            msm: batch::msm::Workspace {
                encodings: &mut self.encodings,
                buckets: &mut self.buckets,
                jacobian_buckets: &mut self.jacobian_buckets,
            },
        };
        let outcome = match self.family {
            Family::Bip340 => {
                let items: Vec<_> = black_box(&self.rows)
                    .iter()
                    .map(|r| batch::Item {
                        public_key: &r.key[..32],
                        message: &r.message,
                        signature: &r.signature[..64],
                    })
                    .collect();
                let items = black_box(items.as_slice());
                match self.mode {
                    Mode::Aggregate(algorithm) => Outcome::BipAggregate(black_box(
                        batch::verify_bip340_batch(items, &mut workspace, black_box(algorithm)),
                    )),
                    Mode::Fallback(algorithm) => {
                        Outcome::BipFallback(black_box(batch::verify_bip340_batch_with_fallback(
                            items,
                            &mut workspace,
                            black_box(algorithm),
                            &mut self.verdicts,
                        )))
                    }
                    Mode::Individual => {
                        let mut error = None;
                        for (i, item) in items.iter().enumerate() {
                            match black_box(secp::schnorr_verify(
                                item.public_key,
                                item.message,
                                item.signature,
                            )) {
                                Ok(valid) => self.verdicts[i] = valid,
                                Err(e) => {
                                    error = Some(e);
                                    self.verdicts[i] = false;
                                }
                            }
                        }
                        Outcome::Individual(error)
                    }
                }
            }
            Family::ExplicitR => {
                let items: Vec<_> = black_box(&self.rows)
                    .iter()
                    .map(|r| explicit::Item {
                        public_key: &r.key,
                        digest: &r.digest,
                        signature: &r.signature,
                    })
                    .collect();
                let items = black_box(items.as_slice());
                match self.mode {
                    Mode::Aggregate(algorithm) => {
                        Outcome::ExplicitAggregate(black_box(explicit::verify_batch(
                            items,
                            &mut workspace,
                            black_box(algorithm),
                            LowSPolicy::RequireLowS,
                        )))
                    }
                    Mode::Fallback(algorithm) => {
                        Outcome::ExplicitFallback(black_box(explicit::verify_batch_with_fallback(
                            items,
                            &mut workspace,
                            black_box(algorithm),
                            LowSPolicy::RequireLowS,
                            &mut self.verdicts,
                        )))
                    }
                    Mode::Individual => {
                        let mut error = None;
                        for (i, item) in items.iter().enumerate() {
                            let result =
                                ExplicitRSignature::from_bytes(item.signature).and_then(|s| {
                                    s.verify_prehash(
                                        item.public_key,
                                        item.digest,
                                        secp::LowSPolicy::RequireLowS,
                                    )
                                });
                            match black_box(result) {
                                Ok(valid) => self.verdicts[i] = valid,
                                Err(e) => {
                                    error = Some(e);
                                    self.verdicts[i] = false;
                                }
                            }
                        }
                        Outcome::Individual(error)
                    }
                }
            }
        };
        match black_box(outcome) {
            Outcome::BipAggregate(Ok(valid)) | Outcome::ExplicitAggregate(Ok(valid)) => {
                checksum ^= valid as u64
            }
            Outcome::BipFallback(Ok(report)) | Outcome::ExplicitFallback(Ok(report)) => {
                checksum ^= report_checksum(report)
            }
            Outcome::Individual(None) => checksum ^= self.rows.len() as u64,
            _ => checksum ^= u64::MAX,
        }
        if matches!(self.mode, Mode::Fallback(_) | Mode::Individual) {
            for (i, valid) in black_box(&self.verdicts).iter().enumerate() {
                checksum = checksum.rotate_left(3) ^ (*valid as u64) ^ (i as u64).rotate_left(13);
            }
        }
        black_box(&self.verdicts);
        self.outcome = Some(outcome);
        checksum
    }
    fn check(&mut self) -> Result<(), String> {
        let all_valid = self.rows.iter().all(|r| r.expected);
        let report = match self.outcome.ok_or("weighted operation has not run")? {
            Outcome::BipAggregate(Ok(valid)) | Outcome::ExplicitAggregate(Ok(valid)) => {
                if valid != all_valid {
                    return Err("weighted aggregate acceptance mismatch".into());
                }
                return Ok(());
            }
            Outcome::BipFallback(Ok(report)) | Outcome::ExplicitFallback(Ok(report)) => {
                Some(report)
            }
            Outcome::Individual(None) => None,
            error => return Err(format!("weighted operation failed: {error:?}")),
        };
        for (i, (row, valid)) in self.rows.iter().zip(&self.verdicts).enumerate() {
            if *valid != row.expected {
                return Err(format!(
                    "weighted individual/fallback verdict mismatch at row{i}"
                ));
            }
        }
        if let Some(report) = report {
            let invalid = self.rows.iter().filter(|r| !r.expected).count();
            if report.aggregate_attempts != 1
                || report.aggregate_accepted != all_valid
                || report.invalid != invalid
                || report.individual_checks != if all_valid { 0 } else { self.rows.len() }
            {
                return Err(format!(
                    "weighted fallback work report mismatch: {report:?}"
                ));
            }
        }
        Ok(())
    }
}

macro_rules! case {
    ($fn:ident, $family:ident, $mode:expr) => {
        fn $fn(params: &Params) -> Result<Box<dyn Operation>, String> {
            Ok(Box::new(setup(params, Family::$family, $mode)?))
        }
    };
}
fn pippenger(bits: u8) -> Algorithm {
    Algorithm::Pippenger(Window::new(bits).unwrap())
}
fn signed_pippenger(bits: u8) -> Algorithm {
    Algorithm::SignedPippenger(Window::new(bits).unwrap())
}
fn glv_pippenger(bits: u8) -> Algorithm {
    Algorithm::GlvPippenger(Window::new(bits).unwrap())
}
fn jacobian_pippenger(bits: u8) -> Algorithm {
    Algorithm::JacobianPippenger(Window::new(bits).unwrap())
}
fn jacobian_glv_pippenger(bits: u8) -> Algorithm {
    Algorithm::JacobianGlvPippenger(Window::new(bits).unwrap())
}
case!(bip_individual, Bip340, Mode::Individual);
case!(bip_w4, Bip340, Mode::Aggregate(pippenger(4)));
case!(bip_w5, Bip340, Mode::Aggregate(pippenger(5)));
case!(bip_w6, Bip340, Mode::Aggregate(pippenger(6)));
case!(bip_w7, Bip340, Mode::Aggregate(pippenger(7)));
case!(bip_signed_w4, Bip340, Mode::Aggregate(signed_pippenger(4)));
case!(bip_signed_w5, Bip340, Mode::Aggregate(signed_pippenger(5)));
case!(bip_signed_w6, Bip340, Mode::Aggregate(signed_pippenger(6)));
case!(bip_signed_w7, Bip340, Mode::Aggregate(signed_pippenger(7)));

case!(bip_glv_w5, Bip340, Mode::Aggregate(glv_pippenger(5)));
case!(bip_glv_w6, Bip340, Mode::Aggregate(glv_pippenger(6)));
case!(bip_glv_w7, Bip340, Mode::Aggregate(glv_pippenger(7)));
case!(bip_glv_w8, Bip340, Mode::Aggregate(glv_pippenger(8)));
case!(
    bip_jacobian_w6,
    Bip340,
    Mode::Aggregate(jacobian_pippenger(6))
);
case!(
    bip_jacobian_w7,
    Bip340,
    Mode::Aggregate(jacobian_pippenger(7))
);
case!(
    bip_jacobian_glv_w7,
    Bip340,
    Mode::Aggregate(jacobian_glv_pippenger(7))
);
case!(
    bip_jacobian_glv_w8,
    Bip340,
    Mode::Aggregate(jacobian_glv_pippenger(8))
);
case!(bip_straus, Bip340, Mode::Aggregate(Algorithm::BinaryStraus));
case!(bip_fallback, Bip340, Mode::Fallback(pippenger(5)));
case!(
    bip_straus_fallback,
    Bip340,
    Mode::Fallback(Algorithm::BinaryStraus)
);
case!(ecdsa_individual, ExplicitR, Mode::Individual);
case!(ecdsa_w4, ExplicitR, Mode::Aggregate(pippenger(4)));
case!(ecdsa_w5, ExplicitR, Mode::Aggregate(pippenger(5)));
case!(ecdsa_w6, ExplicitR, Mode::Aggregate(pippenger(6)));
case!(ecdsa_w7, ExplicitR, Mode::Aggregate(pippenger(7)));
case!(
    ecdsa_signed_w4,
    ExplicitR,
    Mode::Aggregate(signed_pippenger(4))
);
case!(
    ecdsa_signed_w5,
    ExplicitR,
    Mode::Aggregate(signed_pippenger(5))
);
case!(
    ecdsa_signed_w6,
    ExplicitR,
    Mode::Aggregate(signed_pippenger(6))
);
case!(
    ecdsa_signed_w7,
    ExplicitR,
    Mode::Aggregate(signed_pippenger(7))
);

case!(ecdsa_glv_w5, ExplicitR, Mode::Aggregate(glv_pippenger(5)));
case!(ecdsa_glv_w6, ExplicitR, Mode::Aggregate(glv_pippenger(6)));
case!(ecdsa_glv_w7, ExplicitR, Mode::Aggregate(glv_pippenger(7)));
case!(ecdsa_glv_w8, ExplicitR, Mode::Aggregate(glv_pippenger(8)));
case!(
    ecdsa_jacobian_w6,
    ExplicitR,
    Mode::Aggregate(jacobian_pippenger(6))
);
case!(
    ecdsa_jacobian_w7,
    ExplicitR,
    Mode::Aggregate(jacobian_pippenger(7))
);
case!(
    ecdsa_jacobian_glv_w7,
    ExplicitR,
    Mode::Aggregate(jacobian_glv_pippenger(7))
);
case!(
    ecdsa_jacobian_glv_w8,
    ExplicitR,
    Mode::Aggregate(jacobian_glv_pippenger(8))
);
case!(
    ecdsa_straus,
    ExplicitR,
    Mode::Aggregate(Algorithm::BinaryStraus)
);
case!(ecdsa_fallback, ExplicitR, Mode::Fallback(pippenger(5)));
case!(
    ecdsa_straus_fallback,
    ExplicitR,
    Mode::Fallback(Algorithm::BinaryStraus)
);

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "batch.bip340.individual-fresh",
            description: "N fastest root BIP340 verifications with fresh key parse; descriptor Vec included",
            prepare: bip_individual,
        },
        Case {
            id: "batch.bip340.transcript-pippenger-w4",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; unsigned window4 MSM",
            prepare: bip_w4,
        },
        Case {
            id: "batch.bip340.transcript-pippenger-w5",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; unsigned window5 MSM",
            prepare: bip_w5,
        },
        Case {
            id: "batch.bip340.transcript-pippenger-w6",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; unsigned window6 MSM",
            prepare: bip_w6,
        },
        Case {
            id: "batch.bip340.transcript-pippenger-w7",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; unsigned window7 MSM",
            prepare: bip_w7,
        },
        Case {
            id: "batch.bip340.transcript-signed-pippenger-w4",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; signed affine window4 MSM",
            prepare: bip_signed_w4,
        },
        Case {
            id: "batch.bip340.transcript-signed-pippenger-w5",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; signed affine window5 MSM",
            prepare: bip_signed_w5,
        },
        Case {
            id: "batch.bip340.transcript-signed-pippenger-w6",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; signed affine window6 MSM",
            prepare: bip_signed_w6,
        },
        Case {
            id: "batch.bip340.transcript-signed-pippenger-w7",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; signed affine window7 MSM",
            prepare: bip_signed_w7,
        },
        Case {
            id: "batch.bip340.transcript-glv-pippenger-w5",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; GLV signed affine window5 MSM",
            prepare: bip_glv_w5,
        },
        Case {
            id: "batch.bip340.transcript-glv-pippenger-w6",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; GLV signed affine window6 MSM",
            prepare: bip_glv_w6,
        },
        Case {
            id: "batch.bip340.transcript-glv-pippenger-w7",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; GLV signed affine window7 MSM",
            prepare: bip_glv_w7,
        },
        Case {
            id: "batch.bip340.transcript-glv-pippenger-w8",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; GLV signed affine window8 MSM",
            prepare: bip_glv_w8,
        },
        Case {
            id: "batch.bip340.transcript-jacobian-pippenger-w6",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh strict parse; public jacobian signed window6 MSM",
            prepare: bip_jacobian_w6,
        },
        Case {
            id: "batch.bip340.transcript-jacobian-pippenger-w7",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh strict parse; public jacobian signed window7 MSM",
            prepare: bip_jacobian_w7,
        },
        Case {
            id: "batch.bip340.transcript-jacobian-glv-pippenger-w7",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh strict parse; public jacobian-glv signed window7 MSM",
            prepare: bip_jacobian_glv_w7,
        },
        Case {
            id: "batch.bip340.transcript-jacobian-glv-pippenger-w8",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh strict parse; public jacobian-glv signed window8 MSM",
            prepare: bip_jacobian_glv_w8,
        },
        Case {
            id: "batch.bip340.transcript-straus",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh BIP340 parse; binary Straus control",
            prepare: bip_straus,
        },
        Case {
            id: "batch.bip340.transcript-w5-fallback",
            description: "PROTOTYPE fresh BIP340 aggregate; complete N individual checks after failure; window5",
            prepare: bip_fallback,
        },
        Case {
            id: "batch.bip340.transcript-straus-fallback",
            description: "PROTOTYPE fresh BIP340 aggregate; complete N individual checks after failure; binary Straus",
            prepare: bip_straus_fallback,
        },
        Case {
            id: "batch.ecdsa-explicit-r.individual-fresh",
            description: "NONSTANDARD R33||s32: N root point-equation verifications with fresh parse and low-S policy",
            prepare: ecdsa_individual,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-pippenger-w4",
            description: "PROTOTYPE NONSTANDARD R33||s32 deterministic transcript weights; fresh parse; unsigned window4",
            prepare: ecdsa_w4,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-pippenger-w5",
            description: "PROTOTYPE NONSTANDARD R33||s32 deterministic transcript weights; fresh parse; unsigned window5",
            prepare: ecdsa_w5,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-pippenger-w6",
            description: "PROTOTYPE NONSTANDARD R33||s32 deterministic transcript weights; fresh parse; unsigned window6",
            prepare: ecdsa_w6,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-pippenger-w7",
            description: "PROTOTYPE NONSTANDARD R33||s32 deterministic transcript weights; fresh parse; unsigned window7",
            prepare: ecdsa_w7,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-signed-pippenger-w4",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh NONSTANDARD R33||s32 parse with low-S policy; signed affine window4 MSM",
            prepare: ecdsa_signed_w4,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-signed-pippenger-w5",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh NONSTANDARD R33||s32 parse with low-S policy; signed affine window5 MSM",
            prepare: ecdsa_signed_w5,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-signed-pippenger-w6",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh NONSTANDARD R33||s32 parse with low-S policy; signed affine window6 MSM",
            prepare: ecdsa_signed_w6,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-signed-pippenger-w7",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh NONSTANDARD R33||s32 parse with low-S policy; signed affine window7 MSM",
            prepare: ecdsa_signed_w7,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-glv-pippenger-w5",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh NONSTANDARD R33||s32 parse with low-S policy; GLV signed affine window5 MSM",
            prepare: ecdsa_glv_w5,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-glv-pippenger-w6",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh NONSTANDARD R33||s32 parse with low-S policy; GLV signed affine window6 MSM",
            prepare: ecdsa_glv_w6,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-glv-pippenger-w7",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh NONSTANDARD R33||s32 parse with low-S policy; GLV signed affine window7 MSM",
            prepare: ecdsa_glv_w7,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-glv-pippenger-w8",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh NONSTANDARD R33||s32 parse with low-S policy; GLV signed affine window8 MSM",
            prepare: ecdsa_glv_w8,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-jacobian-pippenger-w6",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh strict parse; public jacobian signed window6 MSM",
            prepare: ecdsa_jacobian_w6,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-jacobian-pippenger-w7",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh strict parse; public jacobian signed window7 MSM",
            prepare: ecdsa_jacobian_w7,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-jacobian-glv-pippenger-w7",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh strict parse; public jacobian-glv signed window7 MSM",
            prepare: ecdsa_jacobian_glv_w7,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-jacobian-glv-pippenger-w8",
            description: "PROTOTYPE complete-transcript deterministic weights; fresh strict parse; public jacobian-glv signed window8 MSM",
            prepare: ecdsa_jacobian_glv_w8,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-straus",
            description: "PROTOTYPE NONSTANDARD R33||s32 deterministic transcript weights; fresh parse; binary Straus control",
            prepare: ecdsa_straus,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-w5-fallback",
            description: "PROTOTYPE NONSTANDARD explicit-R aggregate; all N exact checks after failure; window5",
            prepare: ecdsa_fallback,
        },
        Case {
            id: "batch.ecdsa-explicit-r.transcript-straus-fallback",
            description: "PROTOTYPE NONSTANDARD explicit-R aggregate; all N exact checks after failure; binary Straus",
            prepare: ecdsa_straus_fallback,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "native timing diagnostic; no IC instruction or page-cost claim"]
    fn native_fresh_distinct_primary100_sweep() {
        let params = Params {
            message_len: 32,
            batch: 100,
            seed: 7,
            pattern: Pattern::Valid,
            distinct: true,
        };
        for case in cases() {
            if case.id.contains("fallback") {
                continue;
            }
            let mut operation = (case.prepare)(&params).unwrap();
            let start = std::time::Instant::now();
            for iteration in 0..10 {
                black_box(operation.run(black_box(iteration)));
            }
            let elapsed = start.elapsed();
            operation.check().unwrap();
            std::println!(
                "{} N100 fresh-distinct mean_native_ms={:.3}",
                case.id,
                elapsed.as_secs_f64() * 100.0
            );
        }
    }

    #[test]
    fn every_registered_case_checks_patterns_and_both_signer_populations_at_primary100() {
        assert_eq!(cases().len(), 40);
        for case in cases() {
            for distinct in [false, true] {
                for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                    let p = Params {
                        message_len: 32,
                        batch: 100,
                        seed: 7,
                        pattern,
                        distinct,
                    };
                    let mut operation = (case.prepare)(&p).unwrap();
                    assert_eq!(operation.operations_per_run(), 100, "{}", case.id);
                    black_box(operation.run(0));
                    operation
                        .check()
                        .unwrap_or_else(|e| panic!("{}: {e}", case.id));
                }
            }
        }
    }
    #[test]
    fn grouped_driver_consumes_one_complete_cohort_and_reports_all_failed_records() {
        for family in [Family::Bip340, Family::ExplicitR] {
            for count in [1, 8, 32, 100, 128, 500] {
                for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                    let p = Params {
                        message_len: 0,
                        batch: count,
                        seed: 17,
                        pattern,
                        distinct: true,
                    };
                    for algorithm in [
                        pippenger(5),
                        signed_pippenger(6),
                        glv_pippenger(7),
                        jacobian_pippenger(6),
                        jacobian_glv_pippenger(7),
                    ] {
                        let mut operation = setup(&p, family, Mode::Fallback(algorithm)).unwrap();
                        let group = operation.operations_per_run();
                        assert_eq!(group, count);
                        let mut completed = 0;
                        let mut invocations = 0;
                        for i in 0..p.batch / group {
                            black_box(operation.run(i as u64));
                            completed += group;
                            invocations += 1;
                        }
                        assert_eq!((completed, invocations), (count, 1));
                        operation.check().unwrap();
                        let report = match operation.outcome.unwrap() {
                            Outcome::BipFallback(Ok(r)) | Outcome::ExplicitFallback(Ok(r)) => r,
                            other => panic!("{other:?}"),
                        };
                        assert_eq!(
                            report.individual_checks,
                            if operation.rows.iter().all(|r| r.expected) {
                                0
                            } else {
                                count
                            }
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn setup_bounds_reject_before_large_allocations_and_outputs_require_a_run() {
        let mut p = Params {
            message_len: 32,
            batch: 0,
            seed: 1,
            pattern: Pattern::Valid,
            distinct: true,
        };
        assert!(bip_w5(&p).is_err());
        p.batch = 501;
        assert!(ecdsa_w5(&p).is_err());
        p.batch = 500;
        p.message_len = batch::MAX_TOTAL_MESSAGE_BYTES / 500 + 1;
        assert!(bip_w5(&p).is_err());
        p.batch = 1;
        p.message_len = batch::MAX_MESSAGE_BYTES + 1;
        assert!(bip_w5(&p).is_err());
        p.message_len = 32;
        assert!(bip_w5(&p).unwrap().check().is_err());
        let operation = setup(&p, Family::Bip340, Mode::Aggregate(pippenger(5))).unwrap();
        assert_eq!(operation.terms.len(), 3);
        assert_eq!(operation.buckets.len(), 31);
    }
}
