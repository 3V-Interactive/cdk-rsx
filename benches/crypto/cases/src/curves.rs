//! Raw curve fixtures are staged before timing. Named fresh-batch cases include
//! validation/preparation in the timed call. Distinct keys allocate distinct
//! prepared tables; repeated-key cohorts share one table where supported.
//! Patterns affect verification/DH inputs; every generation seed is valid.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_curves::{ed25519 as ed, x25519 as x};

#[cfg(feature = "experimental-batch-inversion")]
mod fixed;
#[cfg(feature = "experimental-batch-inversion")]
mod independent;
use core::hint::black_box;

fn checksum(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0u64, |a, b| a.rotate_left(5) ^ u64::from(*b))
}
fn seed(params: &Params, index: usize, domain: u8) -> [u8; 32] {
    let mut data = [0; 17];
    data[..8].copy_from_slice(&params.seed.to_le_bytes());
    data[8..16].copy_from_slice(&(if params.distinct { index } else { 0 } as u64).to_le_bytes());
    data[16] = domain;
    cdk_rsx_crypto_hash::sha256(&data)
}
fn invalid(pattern: Pattern, index: usize) -> bool {
    match pattern {
        Pattern::Valid => false,
        Pattern::Invalid => true,
        Pattern::Mixed => index % 2 == 1,
    }
}
fn check_params(p: &Params) -> Result<(), String> {
    if p.batch == 0 || p.batch > 1024 || p.message_len > 1024 * 1024 {
        return Err("curve fixture bounds: batch1..1024, message<=1MiB".into());
    }
    Ok(())
}

pub fn cases() -> Vec<Case> {
    let mut cases = vec![
        Case {
            id: "x25519.keygen",
            description: "seed import and fixed-base public derivation; all seeds valid",
            prepare: |p| prepare_x(p, XMode::Keygen),
        },
        Case {
            id: "x25519.dh",
            description: "checked X25519 DH with a separate cached local secret per record",
            prepare: |p| prepare_x(p, XMode::Dh),
        },
        Case {
            id: "ed25519.keygen",
            description: "pure Ed25519 seed expansion and public derivation",
            prepare: |p| prepare_ed(p, EdMode::Keygen),
        },
        Case {
            id: "ed25519.sign",
            description: "stateless pure signing including seed expansion and public derivation",
            prepare: |p| prepare_ed(p, EdMode::Sign),
        },
        Case {
            id: "ed25519.sign.cached-key",
            description: "cached public key; seed expansion remains per signature",
            prepare: |p| prepare_ed(p, EdMode::SignCached),
        },
        Case {
            id: "ed25519.sign.prepared",
            description: "prepared expanded secret and bound public key",
            prepare: |p| prepare_ed(p, EdMode::SignPrepared),
        },
        Case {
            id: "ed25519.secret.prepare",
            description: "expanded-secret preparation including public derivation",
            prepare: |p| prepare_ed(p, EdMode::SecretPrepare),
        },
        Case {
            id: "ed25519.public.validate",
            description: "canonical on-curve non-small-order key validation",
            prepare: |p| prepare_ed(p, EdMode::Validate),
        },
        Case {
            id: "ed25519.public.prepare",
            description: "strict public validation plus native negative-point table",
            prepare: |p| prepare_ed(p, EdMode::PublicPrepare),
        },
        Case {
            id: "ed25519.verify",
            description: "strict pure verification; mixed-order points permitted",
            prepare: |p| prepare_ed(p, EdMode::Verify),
        },
        Case {
            id: "ed25519.verify.prepared",
            description: "strict pure verification with native prepared table",
            prepare: |p| prepare_ed(p, EdMode::VerifyPrepared),
        },
        Case {
            id: "ed25519.verify.many-strict",
            description: "one strict prepared verification per record; exact single policy",
            prepare: |p| prepare_ed(p, EdMode::ManyStrict),
        },
        Case {
            id: "ed25519.verify.batch-prime-order",
            description: "diagnostic reused exact validated key/signature batch; hashing and fresh MSM scratch included",
            prepare: |p| prepare_ed(p, EdMode::BatchPrime),
        },
        Case {
            id: "ed25519.verify.batch-prime-order.fresh",
            description: "fresh raw batch including all key/R/S/subgroup validation, collection allocation and aggregate verification",
            prepare: |p| prepare_ed(p, EdMode::BatchPrimeFresh),
        },
        Case {
            id: "ed25519.verify.batch-prime-order.fresh.affine-w5",
            description: "fresh prime-order policy, exact halving subgroup checks, parsed-point reuse and affine Pippenger window5",
            prepare: |p| prepare_ed(p, EdMode::BatchPrimeFreshAffine(5)),
        },
        Case {
            id: "ed25519.verify.batch-prime-order.fresh.affine-w6",
            description: "fresh prime-order policy, exact halving subgroup checks, parsed-point reuse and affine Pippenger window6",
            prepare: |p| prepare_ed(p, EdMode::BatchPrimeFreshAffine(6)),
        },
        Case {
            id: "ed25519.verify.batch-prime-order.fresh.affine-w7",
            description: "fresh prime-order policy, exact halving subgroup checks, parsed-point reuse and affine Pippenger window7",
            prepare: |p| prepare_ed(p, EdMode::BatchPrimeFreshAffine(7)),
        },
        Case {
            id: "ed25519.verify.batch-prime-order.fresh.fallback",
            description: "fresh prime-order aggregate; failed or malformed batches check every individual record and retain every verdict",
            prepare: |p| prepare_ed(p, EdMode::BatchPrimeFreshFallback),
        },
    ];
    #[cfg(feature = "ed25519-simd128")]
    cases.extend([
        Case {
            id: "ed25519.verify.strict-fresh.scalar-cohort",
            description: "fresh strict singles, common borrowed-record descriptors, all raw key/R/S checks and temporary tables inside call",
            prepare: |p| prepare_ed(p, EdMode::StrictFreshScalar),
        },
        Case {
            id: "ed25519.verify.strict-fresh.simd128x4",
            description: "four independent strict equations using actual SIMD128 radix25.5 widening field arithmetic; fresh parsing and tables, all verdicts",
            prepare: |p| prepare_ed(p, EdMode::StrictFreshSimd),
        },
        Case {
            id: "ed25519.verify.strict-fresh.simd128-dense",
            description: "independent strict equations; SIMD128 doubles and dense distinct-record addition queues, all temporary heap tables inside call",
            prepare: |p| prepare_ed(p, EdMode::StrictFreshSimdDense),
        },
    ]);
    #[cfg(feature = "experimental-batch-inversion")]
    {
        cases.push(Case {
            id: "x25519.dh.one-local-key.scalar-cohort",
            description: "one local secret and many peers; scalar inversions; layout matches shared-inversion cohort",
            prepare: prepare_x_scalar_cohort,
        });
        cases.push(Case {
            id: "x25519.dh.batch-inversion-experimental",
            description: "one local secret and many peers; shared final inversion; caller scratch",
            prepare: prepare_x_batch,
        });
    }
    #[cfg(feature = "experimental-batch-inversion")]
    cases.extend(independent::cases());
    #[cfg(feature = "experimental-batch-inversion")]
    cases.extend(fixed::cases());
    cases
}

enum XMode {
    Keygen,
    Dh,
}
struct XFixture {
    bytes: [u8; 32],
    secret: x::SecretKey,
    public: x::PublicKey,
    expected: Option<[u8; 32]>,
    expected_public: [u8; 32],
    output: [u8; 32],
    valid: bool,
    ran: bool,
}
struct XOperation {
    mode: XMode,
    fixtures: Vec<XFixture>,
}

fn prepare_x(params: &Params, mode: XMode) -> Result<Box<dyn Operation>, String> {
    check_params(params)?;
    let fixtures = (0..params.batch)
        .map(|i| {
            let bytes = seed(params, i, 1);
            let secret = x::SecretKey::from_bytes(bytes);
            let peer = x::SecretKey::from_bytes(seed(params, i, 2));
            let expected_public = *secret.public_key().as_bytes();
            let public = if invalid(params.pattern, i) {
                x::PublicKey::from_bytes([0; 32])
            } else {
                peer.public_key()
            };
            let expected = if invalid(params.pattern, i) {
                None
            } else {
                Some(*peer.agree(&secret.public_key()).unwrap().as_bytes())
            };
            XFixture {
                bytes,
                secret,
                public,
                expected,
                expected_public,
                output: [0; 32],
                valid: false,
                ran: false,
            }
        })
        .collect();
    Ok(Box::new(XOperation { mode, fixtures }))
}

impl Operation for XOperation {
    fn run(&mut self, iteration: u64) -> u64 {
        let i = iteration as usize % self.fixtures.len();
        let fixture = &mut self.fixtures[i];
        fixture.ran = true;
        match self.mode {
            XMode::Keygen => {
                fixture.output = *x::SecretKey::from_bytes(black_box(fixture.bytes))
                    .public_key()
                    .as_bytes();
                fixture.valid = true;
            }
            XMode::Dh => match fixture.secret.agree(black_box(&fixture.public)) {
                Ok(shared) => {
                    fixture.output = *shared.as_bytes();
                    fixture.valid = true;
                }
                Err(x::Error::NonContributory) => {
                    fixture.output = [0; 32];
                    fixture.valid = false;
                }
                Err(_) => {
                    fixture.output = [0; 32];
                    fixture.valid = false;
                }
            },
        }
        black_box(&fixture.output);
        checksum(&fixture.output) ^ fixture.valid as u64
    }
    fn check(&mut self) -> Result<(), String> {
        for fixture in self.fixtures.iter_mut().filter(|f| f.ran) {
            let okay = match self.mode {
                XMode::Keygen => fixture.valid && fixture.output == fixture.expected_public,
                XMode::Dh => match fixture.expected {
                    Some(expected) => fixture.valid && fixture.output == expected,
                    None => !fixture.valid && fixture.output == [0; 32],
                },
            };
            if !okay {
                return Err("X25519 result differs from prepared peer answer".into());
            }
            fixture.ran = false;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum EdMode {
    Keygen,
    Sign,
    SignCached,
    SignPrepared,
    SecretPrepare,
    Validate,
    PublicPrepare,
    Verify,
    VerifyPrepared,
    ManyStrict,
    BatchPrime,
    BatchPrimeFresh,
    BatchPrimeFreshAffine(usize),
    BatchPrimeFreshFallback,
    #[cfg(feature = "ed25519-simd128")]
    StrictFreshScalar,
    #[cfg(feature = "ed25519-simd128")]
    StrictFreshSimd,
    #[cfg(feature = "ed25519-simd128")]
    StrictFreshSimdDense,
}
impl EdMode {
    fn strict_fresh(self) -> bool {
        #[cfg(feature = "ed25519-simd128")]
        {
            matches!(
                self,
                Self::StrictFreshScalar | Self::StrictFreshSimd | Self::StrictFreshSimdDense
            )
        }
        #[cfg(not(feature = "ed25519-simd128"))]
        {
            false
        }
    }
    fn fresh_batch(self) -> bool {
        matches!(
            self,
            Self::BatchPrimeFresh | Self::BatchPrimeFreshAffine(_) | Self::BatchPrimeFreshFallback
        )
    }
    fn grouped(self) -> bool {
        self.strict_fresh()
            || self.fresh_batch()
            || matches!(self, Self::ManyStrict | Self::BatchPrime)
    }
}
struct EdKey {
    seed: [u8; 32],
    public: [u8; 32],
    signing: Option<Box<ed::SigningKey>>,
    prepared_secret: Option<Box<ed::PreparedSigningKey>>,
    prepared_public: Option<Box<ed::PreparedPublicKey>>,
}
struct EdRecord {
    key: usize,
    message: Vec<u8>,
    signature: [u8; 64],
    signing_answer: [u8; 64],
    valid: bool,
    output: [u8; 64],
    actual_valid: bool,
    ran: bool,
}
struct EdOperation {
    mode: EdMode,
    keys: Vec<EdKey>,
    records: Vec<EdRecord>,
    batch: Option<ed::PrimeOrderBatch>,
    batch_result: Option<Result<bool, ed::Error>>,
    batch_report: Option<ed::BatchReport>,
    last: usize,
    output: [u8; 64],
    valid: bool,
    answers: Vec<bool>,
    #[cfg(feature = "ed25519-simd128")]
    strict_results: Vec<Result<bool, ed::Error>>,
    public_output: Option<Box<ed::PreparedPublicKey>>,
    secret_output: Option<Box<ed::PreparedSigningKey>>,
}

fn prepare_ed(p: &Params, mode: EdMode) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(ed_operation(p, mode)?))
}

fn ed_operation(p: &Params, mode: EdMode) -> Result<EdOperation, String> {
    check_params(p)?;
    let count = if p.distinct { p.batch } else { 1 };
    let keys: Vec<_> = (0..count)
        .map(|i| {
            let seed = seed(p, i, 11);
            let signing = ed::SigningKey::from_seed(&seed);
            let public = signing.public_key();
            let prepared_secret = matches!(mode, EdMode::SignPrepared)
                .then(|| Box::new(ed::PreparedSigningKey::from_seed(&seed)));
            let prepared_public = matches!(mode, EdMode::VerifyPrepared | EdMode::ManyStrict)
                .then(|| Box::new(ed::PreparedPublicKey::from_bytes(&public).unwrap()));
            EdKey {
                seed,
                public,
                signing: matches!(mode, EdMode::SignCached).then(|| Box::new(signing)),
                prepared_secret,
                prepared_public,
            }
        })
        .collect();
    let records: Vec<_> = (0..p.batch)
        .map(|i| {
            let key = if p.distinct { i } else { 0 };
            let mut message: Vec<u8> = (0..p.message_len)
                .map(|j| (j as u8).wrapping_add(if p.distinct { i as u8 } else { 0 }))
                .collect();
            if mode.fresh_batch() {
                // Fresh one-key cohorts also need distinct messages/signatures.
                // Preserve the exact requested length; empty or tiny domains
                // cannot represent arbitrarily many distinct pure signatures.
                for (byte, index_byte) in message.iter_mut().zip((i as u64).to_le_bytes()) {
                    *byte = index_byte;
                }
            }
            let signing_answer = ed::sign(&keys[key].seed, &message);
            let valid = !invalid(p.pattern, i);
            let signature = if valid {
                signing_answer
            } else {
                ed::sign(&seed(p, i, 12), &message)
            };
            EdRecord {
                key,
                message,
                signature,
                signing_answer,
                valid,
                output: [0; 64],
                actual_valid: false,
                ran: false,
            }
        })
        .collect();
    let batch = if matches!(mode, EdMode::BatchPrime) {
        let public: Vec<_> = records.iter().map(|r| keys[r.key].public).collect();
        let signatures: Vec<_> = records.iter().map(|r| r.signature).collect();
        Some(
            ed::PrimeOrderBatch::new(&public, &signatures)
                .map_err(|e| format!("batch preparation: {e:?}"))?,
        )
    } else {
        None
    };
    // Preparation kernels overwrite caller-owned result storage. Allocate its
    // Box during setup so the timed factory retains its allocation-free API.
    // Other modes reserve only a pointer-sized None, not an inline table.
    let public_output = matches!(mode, EdMode::PublicPrepare)
        .then(|| Box::new(ed::PreparedPublicKey::from_bytes(&keys[0].public).unwrap()));
    let secret_output = matches!(mode, EdMode::SecretPrepare)
        .then(|| Box::new(ed::PreparedSigningKey::from_seed(&keys[0].seed)));
    Ok(EdOperation {
        mode,
        keys,
        records,
        batch,
        batch_result: None,
        batch_report: None,
        last: 0,
        output: [0; 64],
        valid: false,
        answers: vec![false; p.batch],
        #[cfg(feature = "ed25519-simd128")]
        strict_results: if mode.strict_fresh() {
            vec![Err(ed::Error::Bounds); p.batch]
        } else {
            Vec::new()
        },
        public_output,
        secret_output,
    })
}

impl Operation for EdOperation {
    fn operations_per_run(&self) -> usize {
        if self.mode.grouped() {
            self.records.len()
        } else {
            1
        }
    }
    fn run(&mut self, iteration: u64) -> u64 {
        self.last = iteration as usize % self.records.len();
        let r = &self.records[self.last];
        let key = &self.keys[r.key];
        self.valid = true;
        match self.mode {
            EdMode::Keygen => self.output[..32]
                .copy_from_slice(&ed::SigningKey::from_seed(black_box(&key.seed)).public_key()),
            EdMode::Sign => self.output = ed::sign(black_box(&key.seed), black_box(&r.message)),
            EdMode::SignCached => {
                self.output = key.signing.as_ref().unwrap().sign(black_box(&r.message))
            }
            EdMode::SignPrepared => {
                self.output = key
                    .prepared_secret
                    .as_ref()
                    .unwrap()
                    .sign(black_box(&r.message))
            }
            EdMode::SecretPrepare => {
                **self.secret_output.as_mut().unwrap() =
                    ed::PreparedSigningKey::from_seed(black_box(&key.seed));
                self.output[..32]
                    .copy_from_slice(self.secret_output.as_ref().unwrap().public_key());
            }
            EdMode::Validate => {
                let public = if r.valid { key.public } else { [0; 32] };
                self.valid = ed::PublicKey::from_bytes(black_box(&public)).is_ok();
            }
            EdMode::PublicPrepare => {
                **self.public_output.as_mut().unwrap() =
                    ed::PreparedPublicKey::from_bytes(black_box(&key.public)).unwrap();
                self.output[..32].copy_from_slice(self.public_output.as_ref().unwrap().as_bytes());
            }
            EdMode::Verify => {
                self.valid = ed::verify(
                    black_box(&key.public),
                    black_box(&r.message),
                    black_box(&r.signature),
                )
                .unwrap_or(false)
            }
            EdMode::VerifyPrepared => {
                self.valid = key
                    .prepared_public
                    .as_ref()
                    .unwrap()
                    .verify(black_box(&r.message), black_box(&r.signature))
                    .unwrap_or(false)
            }
            EdMode::ManyStrict => {
                let mut all = true;
                for (r, answer) in self.records.iter().zip(&mut self.answers) {
                    *answer = self.keys[r.key]
                        .prepared_public
                        .as_ref()
                        .unwrap()
                        .verify(black_box(&r.message), black_box(&r.signature))
                        .unwrap_or(false);
                    all &= *answer;
                }
                black_box(&self.answers);
                self.valid = all;
            }
            #[cfg(feature = "ed25519-simd128")]
            EdMode::StrictFreshScalar | EdMode::StrictFreshSimd | EdMode::StrictFreshSimdDense => {
                // Both controls allocate the same descriptor array in the body.
                // Each descriptor still points to its original raw input bytes.
                let items: Vec<_> = self
                    .records
                    .iter()
                    .map(|record| ed::VerificationItem {
                        key: &self.keys[record.key].public,
                        message: &record.message,
                        signature: &record.signature,
                    })
                    .collect();
                if matches!(self.mode, EdMode::StrictFreshSimdDense) {
                    ed::verify_strict_simd128_dense(
                        black_box(&items),
                        black_box(&mut self.strict_results),
                    )
                    .unwrap();
                } else if matches!(self.mode, EdMode::StrictFreshSimd) {
                    ed::verify_strict_simd128(
                        black_box(&items),
                        black_box(&mut self.strict_results),
                    )
                    .unwrap();
                } else {
                    for (item, result) in black_box(&items).iter().zip(&mut self.strict_results) {
                        *result = ed::verify(item.key, item.message, item.signature);
                    }
                }
                self.valid = self.strict_results.iter().all(|result| *result == Ok(true));
                black_box(&self.strict_results);
            }
            EdMode::BatchPrime => {
                // This reference array and upstream scratch allocation are
                // deliberately inside the measured operation and documented.
                let messages: Vec<_> = self.records.iter().map(|r| r.message.as_slice()).collect();
                let result = self.batch.as_ref().unwrap().verify(black_box(&messages));
                self.valid = result.unwrap_or(false);
                self.batch_result = Some(result);
            }
            EdMode::BatchPrimeFresh
            | EdMode::BatchPrimeFreshAffine(_)
            | EdMode::BatchPrimeFreshFallback => {
                // Collect from raw bytes and construct the checked batch on
                // every run. All canonical/non-small-order/subgroup validation,
                // collection/checked-state allocation and upstream transcript/
                // multiscalar scratch are deliberately inside the timer.
                let public: Vec<_> = self
                    .records
                    .iter()
                    .map(|r| self.keys[r.key].public)
                    .collect();
                let signatures: Vec<_> = self.records.iter().map(|r| r.signature).collect();
                let messages: Vec<_> = self.records.iter().map(|r| r.message.as_slice()).collect();
                let result = if matches!(self.mode, EdMode::BatchPrimeFreshFallback) {
                    ed::verify_prime_order_batch_with_fallback(
                        black_box(&public),
                        black_box(&messages),
                        black_box(&signatures),
                        black_box(&mut self.answers),
                    )
                    .map(|report| {
                        self.batch_report = Some(report);
                        self.answers.iter().all(|answer| *answer)
                    })
                } else {
                    ed::PrimeOrderBatch::new(black_box(&public), black_box(&signatures)).and_then(
                        |batch| match self.mode {
                            EdMode::BatchPrimeFreshAffine(window) => {
                                batch.verify_affine(black_box(&messages), window)
                            }
                            _ => batch.verify(black_box(&messages)),
                        },
                    )
                };
                self.valid = result.unwrap_or(false);
                self.batch_result = Some(result);
            }
        }
        black_box(&self.output);
        black_box(self.valid);
        black_box(&self.public_output);
        black_box(&self.secret_output);
        black_box(&self.batch_result);
        black_box(&self.batch_report);
        black_box(&self.answers);
        if !self.mode.grouped() {
            let r = &mut self.records[self.last];
            r.output = self.output;
            r.actual_valid = self.valid;
            r.ran = true;
        }
        checksum(&self.output) ^ self.valid as u64
    }
    fn check(&mut self) -> Result<(), String> {
        #[cfg(feature = "ed25519-simd128")]
        if self.mode.strict_fresh() {
            if !self
                .strict_results
                .iter()
                .zip(&self.records)
                .all(|(result, record)| *result == Ok(record.valid))
            {
                return Err(
                    "fresh strict SIMD/scalar result differs from individual fixture policy".into(),
                );
            }
            return Ok(());
        }
        if matches!(self.mode, EdMode::ManyStrict) {
            if !self
                .answers
                .iter()
                .zip(&self.records)
                .all(|(answer, r)| *answer == r.valid)
            {
                return Err("strict verification cohort differs from fixture policy".into());
            }
        } else if self.mode.fresh_batch() || matches!(self.mode, EdMode::BatchPrime) {
            let expected = Ok(self.records.iter().all(|r| r.valid));
            if self.batch_result != Some(expected) {
                return Err(format!(
                    "prime-order aggregate result {:?} differs from {expected:?}; preparation errors are not aggregate failures",
                    self.batch_result
                ));
            }
            if matches!(self.mode, EdMode::BatchPrimeFreshFallback) {
                if !self
                    .answers
                    .iter()
                    .zip(&self.records)
                    .all(|(answer, r)| *answer == r.valid)
                {
                    return Err("prime-order fallback verdict differs from fixture policy".into());
                }
                let expected_report = ed::BatchReport {
                    aggregate_accepted: expected == Ok(true),
                    individual_checks: if expected == Ok(true) {
                        0
                    } else {
                        self.records.len()
                    },
                };
                if self.batch_report != Some(expected_report) {
                    return Err(
                        "prime-order fallback did not check the complete failed batch".into(),
                    );
                }
            }
        } else {
            for r in self.records.iter_mut().filter(|r| r.ran) {
                let key = &self.keys[r.key];
                let okay = match self.mode {
                    EdMode::Keygen | EdMode::SecretPrepare | EdMode::PublicPrepare => {
                        r.output[..32] == key.public
                    }
                    EdMode::Sign | EdMode::SignCached | EdMode::SignPrepared => {
                        r.output == r.signing_answer
                    }
                    EdMode::Validate | EdMode::Verify | EdMode::VerifyPrepared => {
                        r.actual_valid == r.valid
                    }
                    _ => unreachable!(),
                };
                if !okay {
                    return Err("Ed25519 complete result differs from fixture policy".into());
                }
                r.ran = false;
            }
        }
        Ok(())
    }
}

#[cfg(feature = "experimental-batch-inversion")]
struct XBatch {
    shared_inversion: bool,
    secret: x::SecretKey,
    peers: Vec<[u8; 32]>,
    outputs: Vec<[u8; 32]>,
    valid: Vec<bool>,
    scratch: Vec<x::BatchScratch>,
    expected: Vec<Option<[u8; 32]>>,
}

#[cfg(feature = "experimental-batch-inversion")]
fn prepare_x_batch(p: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(prepare_x_cohort(p, true)?))
}

#[cfg(feature = "experimental-batch-inversion")]
fn prepare_x_scalar_cohort(p: &Params) -> Result<Box<dyn Operation>, String> {
    Ok(Box::new(prepare_x_cohort(p, false)?))
}

#[cfg(feature = "experimental-batch-inversion")]
fn prepare_x_cohort(p: &Params, shared_inversion: bool) -> Result<XBatch, String> {
    check_params(p)?;
    let secret = x::SecretKey::from_bytes(seed(p, 0, 1));
    let peers: Vec<_> = (0..p.batch)
        .map(|i| {
            if invalid(p.pattern, i) {
                [0; 32]
            } else {
                *x::SecretKey::from_bytes(seed(p, i, 2))
                    .public_key()
                    .as_bytes()
            }
        })
        .collect();
    let expected = peers
        .iter()
        .map(|peer| {
            secret
                .agree(&x::PublicKey::from_bytes(*peer))
                .ok()
                .map(|s| *s.as_bytes())
        })
        .collect();
    Ok(XBatch {
        shared_inversion,
        secret,
        peers,
        outputs: vec![[0; 32]; p.batch],
        valid: vec![false; p.batch],
        scratch: (0..p.batch).map(|_| x::BatchScratch::default()).collect(),
        expected,
    })
}

#[cfg(feature = "experimental-batch-inversion")]
impl Operation for XBatch {
    fn operations_per_run(&self) -> usize {
        self.peers.len()
    }
    fn run(&mut self, _: u64) -> u64 {
        if self.shared_inversion {
            self.secret
                .agree_batch_experimental(
                    black_box(&self.peers),
                    black_box(&mut self.outputs),
                    &mut self.valid,
                    &mut self.scratch,
                )
                .unwrap();
        } else {
            // The control keeps exactly the same single local secret, peers,
            // output/validity buffers and reserved scratch allocation. Only the
            // multiplication API changes; unused scratch is not artificially
            // touched in the scalar path.
            for ((peer, output), valid) in self
                .peers
                .iter()
                .zip(&mut self.outputs)
                .zip(&mut self.valid)
            {
                match self
                    .secret
                    .agree(&x::PublicKey::from_bytes(*black_box(peer)))
                {
                    Ok(shared) => {
                        *output = *shared.as_bytes();
                        *valid = true;
                    }
                    Err(x::Error::NonContributory) => {
                        *output = [0; 32];
                        *valid = false;
                    }
                    Err(error) => panic!("unexpected scalar agreement error: {error:?}"),
                }
            }
        }
        black_box(&self.outputs);
        black_box(&self.valid);
        self.outputs.iter().fold(0, |a, o| a ^ checksum(o))
            ^ self.valid.iter().filter(|v| **v).count() as u64
    }
    fn check(&mut self) -> Result<(), String> {
        for (i, expected) in self.expected.iter().enumerate() {
            match expected {
                Some(value) if self.valid[i] && &self.outputs[i] == value => (),
                None if !self.valid[i] && self.outputs[i] == [0; 32] => (),
                _ => {
                    return Err(format!(
                        "experimental X25519 batch result {i} differs from scalar control"
                    ));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_cases_check_valid_invalid_and_mixed() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            for distinct in [false, true] {
                for case in cases() {
                    let p = Params {
                        message_len: 33,
                        batch: 3,
                        seed: 17,
                        pattern,
                        distinct,
                    };
                    let mut operation = (case.prepare)(&p).unwrap();
                    for i in 0..3 {
                        operation.run(i);
                        operation
                            .check()
                            .unwrap_or_else(|e| panic!("{}: {e}", case.id));
                    }
                }
            }
        }
    }

    fn cohort(case: Case, p: Params) {
        let mut operation = (case.prepare)(&p).unwrap();
        let group = operation.operations_per_run();
        assert_ne!(group, 0);
        assert_eq!(p.batch % group, 0);
        let calls = p.batch / group;
        for round in 0..2 {
            for i in 0..calls {
                operation.run((round * calls + i) as u64);
            }
            operation
                .check()
                .unwrap_or_else(|e| panic!("{} batch{}: {e}", case.id, p.batch));
        }
    }

    #[test]
    fn driver_checks_whole_eight_record_cohorts_and_large_batches() {
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            for message_len in [0, 65] {
                for distinct in [false, true] {
                    for case in cases() {
                        cohort(
                            case,
                            Params {
                                message_len,
                                batch: 8,
                                seed: 23,
                                pattern,
                                distinct,
                            },
                        );
                    }
                }
            }
        }
        for id in [
            "ed25519.verify.prepared",
            "ed25519.verify.many-strict",
            "ed25519.verify.batch-prime-order",
            "x25519.dh.one-local-key.scalar-cohort",
            "x25519.dh.batch-inversion-experimental",
        ] {
            if let Some(case) = cases().into_iter().find(|c| c.id == id) {
                cohort(
                    case,
                    Params {
                        message_len: 32,
                        batch: 500,
                        seed: 23,
                        pattern: Pattern::Mixed,
                        distinct: false,
                    },
                );
            }
        }
    }

    #[test]
    fn ordinary_ed_key_metadata_does_not_reserve_native_tables() {
        // The inactive mode's per-key stride must stay small even in a
        // 500-key cohort; prepared table payloads live in their owned Boxes.
        assert!(core::mem::size_of::<EdKey>() <= 128);
        assert!(core::mem::size_of::<ed::PreparedPublicKey>() > 4 * core::mem::size_of::<EdKey>());
    }

    #[test]
    fn fresh_prime_batches_match_individuals_and_checked_batch_at_real_cohort_sizes() {
        for batch in [1, 8, 32, 100, 128, 500] {
            for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
                for distinct in [false, true] {
                    let p = Params {
                        message_len: 256,
                        batch,
                        seed: 61,
                        pattern,
                        distinct,
                    };
                    let mut operation = ed_operation(&p, EdMode::BatchPrimeFresh).unwrap();
                    assert!(operation.batch.is_none());
                    assert!(operation.batch_result.is_none());
                    assert!(operation.check().is_err());
                    assert_eq!(operation.operations_per_run(), batch);
                    assert_eq!(operation.keys.len(), if distinct { batch } else { 1 });
                    let public: Vec<_> = operation
                        .records
                        .iter()
                        .map(|r| operation.keys[r.key].public)
                        .collect();
                    let signatures: Vec<_> =
                        operation.records.iter().map(|r| r.signature).collect();
                    let messages: Vec<_> = operation
                        .records
                        .iter()
                        .map(|r| r.message.as_slice())
                        .collect();
                    // Invalid/mixed records remain well-formed prime-order
                    // signatures under a different key; preparation must pass.
                    let checked = ed::PrimeOrderBatch::new(&public, &signatures).unwrap();
                    let expected = operation.records.iter().all(|r| r.valid);
                    assert_eq!(checked.verify(&messages), Ok(expected));
                    for ((key, signature), record) in
                        public.iter().zip(&signatures).zip(&operation.records)
                    {
                        assert_eq!(
                            ed::verify(key, &record.message, signature),
                            Ok(record.valid)
                        );
                    }
                    if batch == 100 && matches!(pattern, Pattern::Valid) {
                        let unique: std::collections::BTreeSet<_> = signatures.iter().collect();
                        assert_eq!(unique.len(), 100, "fresh one-key and many-key signatures");
                    }
                    operation.run(0);
                    assert_eq!(operation.batch_result, Some(Ok(expected)));
                    operation.check().unwrap();
                }
            }
        }
    }

    #[test]
    fn fresh_prime_batches_revalidate_raw_inputs_and_preserve_preparation_errors() {
        let p = Params {
            message_len: 32,
            batch: 8,
            seed: 71,
            pattern: Pattern::Invalid,
            distinct: false,
        };
        let mut operation = ed_operation(&p, EdMode::BatchPrimeFresh).unwrap();
        operation.run(0);
        assert_eq!(operation.batch_result, Some(Ok(false)));
        operation.check().unwrap();

        let saved_signature = operation.records[0].signature;
        operation.records[0].signature[32..].fill(0xff);
        operation.run(1);
        assert_eq!(
            operation.batch_result,
            Some(Err(ed::Error::InvalidSignature))
        );
        assert!(operation.check().is_err());
        operation.records[0].signature = saved_signature;

        let saved_public = operation.keys[0].public;
        operation.keys[0].public = [0; 32];
        operation.run(2);
        assert_eq!(
            operation.batch_result,
            Some(Err(ed::Error::InvalidPublicKey))
        );
        assert!(operation.check().is_err());
        operation.keys[0].public = saved_public;

        operation.run(3);
        assert_eq!(operation.batch_result, Some(Ok(false)));
        operation.check().unwrap();
    }

    #[cfg(feature = "experimental-batch-inversion")]
    #[test]
    fn matched_one_local_key_controls_share_every_peer_and_verdict() {
        let check_pair = |p: Params| {
            let mut scalar = prepare_x_cohort(&p, false).unwrap();
            let mut batched = prepare_x_cohort(&p, true).unwrap();
            assert_eq!(scalar.secret.public_key(), batched.secret.public_key());
            assert_eq!(scalar.peers, batched.peers);
            assert_eq!(scalar.expected, batched.expected);
            assert_eq!(scalar.scratch.len(), batched.scratch.len());
            assert_eq!(scalar.operations_per_run(), p.batch);
            assert_eq!(batched.operations_per_run(), p.batch);
            for iteration in 0..2 {
                assert_eq!(scalar.run(iteration), batched.run(iteration));
                scalar.check().unwrap();
                batched.check().unwrap();
                assert_eq!(scalar.outputs, batched.outputs);
                assert_eq!(scalar.valid, batched.valid);
            }
        };
        for pattern in [Pattern::Valid, Pattern::Invalid, Pattern::Mixed] {
            for distinct in [false, true] {
                for batch in [1, 8] {
                    check_pair(Params {
                        message_len: 32,
                        batch,
                        seed: 37,
                        pattern,
                        distinct,
                    });
                }
            }
        }
        check_pair(Params {
            message_len: 32,
            batch: 500,
            seed: 37,
            pattern: Pattern::Mixed,
            distinct: true,
        });
    }
}
