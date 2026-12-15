//! ML-DSA-44. Public deterministic fixture entropy only. Each run processes
//! the entire staged cohort and checks every output after the body timer.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params, Pattern};
use cdk_rsx_crypto_hash::blake3;
use cdk_rsx_crypto_mldsa::{
    EXPANDED_SECRET_KEY_BYTES, KeyPair, PUBLIC_KEY_BYTES, PublicKey, SIGNATURE_BYTES, Signature,
    SigningKey, VerificationScratch, keygen_from_seed,
};
use std::hint::black_box;
use zeroize::Zeroizing;

const CONTEXT: &[u8] = b"rsx/mldsa44";

fn validate(p: &Params, verifying: bool) -> Result<(), String> {
    if !(1..=500).contains(&p.batch)
        || p.message_len > 1 << 20
        || p.batch * p.message_len > 64 << 20
    {
        return Err("ML-DSA fixture exceeds batch or message bounds".into());
    }
    if !verifying && p.pattern != Pattern::Valid {
        return Err("ML-DSA keygen and signing require valid inputs".into());
    }
    Ok(())
}

fn identity(p: &Params, i: usize) -> usize {
    if p.distinct { i } else { 0 }
}

fn fixture(p: &Params, id: usize, domain: &[u8]) -> blake3::Hasher {
    let mut hash = blake3::Hasher::new();
    hash.update(CONTEXT);
    hash.update(domain);
    hash.update(&p.seed.to_le_bytes());
    hash.update(&(id as u64).to_le_bytes());
    hash
}

fn key_seed(p: &Params, i: usize) -> [u8; 32] {
    *fixture(p, i, b"key").finalize().as_bytes()
}

fn input(p: &Params, i: usize) -> (Vec<u8>, [u8; 32]) {
    let id = identity(p, i);
    let mut message = vec![0; p.message_len];
    fixture(p, id, b"msg").finalize_xof().fill(&mut message);
    // Guarantee distinct messages for repeated signers, even on short inputs.
    for (out, byte) in message.iter_mut().zip((id as u16).to_le_bytes()) {
        *out = byte;
    }
    let rnd = *fixture(p, id, b"rnd").finalize().as_bytes();
    (message, rnd)
}

struct KeyRow {
    seed: [u8; 32],
    public: PublicKey,
    secret: Zeroizing<[u8; EXPANDED_SECRET_KEY_BYTES]>,
    result: Option<KeyPair>,
}

struct Generate(Vec<KeyRow>);

fn generate(p: &Params) -> Result<Box<dyn Operation>, String> {
    validate(p, false)?;
    let mut rows = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let seed = key_seed(p, identity(p, i));
        let pair = keygen_from_seed(&seed);
        rows.push(KeyRow {
            seed,
            public: pair.public,
            secret: pair.secret.to_expanded_bytes(),
            result: None,
        });
    }
    Ok(Box::new(Generate(rows)))
}

impl Operation for Generate {
    fn operations_per_run(&self) -> usize {
        self.0.len()
    }

    fn run(&mut self, mut checksum: u64) -> u64 {
        for row in &mut self.0 {
            let pair = row.result.insert(keygen_from_seed(black_box(&row.seed)));
            checksum = checksum.rotate_left(7) ^ u64::from(black_box(pair).public.as_bytes()[0]);
        }
        checksum
    }

    fn check(&mut self) -> Result<(), String> {
        for (i, row) in self.0.iter_mut().enumerate() {
            let pair = row.result.take().ok_or("missing ML-DSA key pair")?;
            if pair.public != row.public || pair.secret.to_expanded_bytes() != row.secret {
                return Err(format!("ML-DSA keygen mismatch at {i}"));
            }
        }
        Ok(())
    }
}

struct SignRow {
    key: SigningKey,
    message: Vec<u8>,
    rnd: [u8; 32],
    expected: Signature,
    result: Option<Signature>,
}

struct Sign(Vec<SignRow>);

fn sign(p: &Params, hedged: bool) -> Result<Box<dyn Operation>, String> {
    validate(p, false)?;
    let mut rows = Vec::with_capacity(p.batch);
    for i in 0..p.batch {
        let pair = keygen_from_seed(&key_seed(p, identity(p, i)));
        let (message, entropy) = input(p, i);
        let rnd = if hedged { entropy } else { [0; 32] };
        let expected = pair
            .secret
            .sign(&message, CONTEXT, &rnd)
            .map_err(|e| format!("ML-DSA signing fixture: {e:?}"))?;
        if !pair.public.verify(&message, CONTEXT, &expected) {
            return Err(format!("invalid ML-DSA signing fixture at {i}"));
        }
        rows.push(SignRow {
            key: pair.secret,
            message,
            rnd,
            expected,
            result: None,
        });
    }
    Ok(Box::new(Sign(rows)))
}

impl Operation for Sign {
    fn operations_per_run(&self) -> usize {
        self.0.len()
    }

    fn run(&mut self, mut checksum: u64) -> u64 {
        for row in &mut self.0 {
            row.result = black_box(&row.key)
                .sign(
                    black_box(&row.message),
                    black_box(CONTEXT),
                    black_box(&row.rnd),
                )
                .ok();
            let byte = black_box(&row.result).as_ref().map_or(0, |sig| sig[0]);
            checksum = checksum.rotate_left(7) ^ u64::from(byte);
        }
        checksum
    }

    fn check(&mut self) -> Result<(), String> {
        for (i, row) in self.0.iter_mut().enumerate() {
            if row.result.take().as_ref() != Some(&row.expected) {
                return Err(format!("ML-DSA signing mismatch or failure at {i}"));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum Backend {
    Upstream,
    Stream,
    Prepared,
    Paired,
}

#[derive(Clone, Copy)]
enum Population {
    Fresh,
    OneKey,
    MixedKeys,
    Early,
}

impl Population {
    fn key_id(self, id: usize) -> usize {
        match self {
            Self::Fresh => id,
            Self::OneKey | Self::Early => 0,
            // Three adjacent signatures under one key, then a singleton.
            Self::MixedKeys => (id / 4) * 2 + usize::from(id % 4 == 3),
        }
    }
}

struct VerifyRow {
    public: [u8; PUBLIC_KEY_BYTES],
    message: Vec<u8>,
    signature: Signature,
    expected: bool,
}

struct Verify {
    rows: Vec<VerifyRow>,
    backend: Backend,
    results: Vec<Option<bool>>,
}

fn verify(
    p: &Params,
    population: Population,
    backend: Backend,
) -> Result<Box<dyn Operation>, String> {
    validate(p, true)?;
    if p.distinct
        && p.batch > 1
        && !matches!(population, Population::Fresh)
        && (p.message_len == 0
            || (p.message_len == 1
                && p.batch > 256
                && !matches!(population, Population::MixedKeys)))
    {
        return Err("insufficient distinct messages per ML-DSA key".into());
    }
    let mut rows = Vec::with_capacity(p.batch);
    let mut key_id = 0;
    let mut pair = keygen_from_seed(&key_seed(p, key_id));
    for i in 0..p.batch {
        let id = population.key_id(identity(p, i));
        if id != key_id {
            pair = keygen_from_seed(&key_seed(p, id));
            key_id = id;
        }
        let (message, rnd) = input(p, i);
        let mut signature = pair
            .secret
            .sign(&message, CONTEXT, &rnd)
            .map_err(|e| format!("ML-DSA verification fixture: {e:?}"))?;
        let expected = match p.pattern {
            Pattern::Valid => true,
            Pattern::Invalid => false,
            Pattern::Mixed => i % 2 == 0,
        };
        if !expected {
            if matches!(population, Population::Early) {
                signature[SIGNATURE_BYTES - 4] = 81; // first hint endpoint > omega
            } else {
                signature[0] ^= 1; // valid encoding, wrong challenge
            }
        }
        if pair.public.verify(&message, CONTEXT, &signature) != expected {
            return Err(format!("ML-DSA verification fixture mismatch at {i}"));
        }
        rows.push(VerifyRow {
            public: *pair.public.as_bytes(),
            message,
            signature,
            expected,
        });
    }
    Ok(Box::new(Verify {
        rows,
        backend,
        results: vec![None; p.batch],
    }))
}

impl Operation for Verify {
    fn operations_per_run(&self) -> usize {
        self.rows.len()
    }

    fn run(&mut self, mut checksum: u64) -> u64 {
        let mut scratch =
            (!matches!(self.backend, Backend::Upstream)).then(VerificationScratch::default);
        let mut results = self.results.iter_mut();
        // Charge key equality, import and matrix preparation inside every
        // invocation. Only adjacent byte-identical public keys can share work.
        for group in black_box(&self.rows).chunk_by(|a, b| a.public == b.public) {
            let key = PublicKey::from_bytes(black_box(&group[0].public)).unwrap();
            let prepared = match self.backend {
                Backend::Prepared => Some(key.prepare()),
                Backend::Paired => Some(key.prepare_paired()),
                Backend::Upstream | Backend::Stream => None,
            };
            for row in group {
                let message = black_box(&row.message);
                let context = black_box(CONTEXT);
                let signature = black_box(&row.signature);
                let accepted = match self.backend {
                    Backend::Upstream => key.verify(message, context, signature),
                    Backend::Stream => key.verify_streaming_with_scratch(
                        message,
                        context,
                        signature,
                        scratch.as_mut().unwrap(),
                    ),
                    Backend::Prepared | Backend::Paired => {
                        prepared.as_ref().unwrap().verify_with_scratch(
                            message,
                            context,
                            signature,
                            scratch.as_mut().unwrap(),
                        )
                    }
                };
                *results.next().unwrap() = Some(black_box(accepted));
                checksum = checksum.rotate_left(7) ^ u64::from(accepted);
            }
        }
        checksum
    }

    fn check(&mut self) -> Result<(), String> {
        for (i, (row, result)) in self.rows.iter().zip(&mut self.results).enumerate() {
            if result.take() != Some(row.expected) {
                return Err(format!("ML-DSA missing or incorrect verdict at {i}"));
            }
        }
        Ok(())
    }
}

pub fn cases() -> Vec<Case> {
    let mut out = vec![
        Case {
            id: "mldsa44.keygen",
            description: "ML-DSA-44 keygen from staged 32-byte seeds, full key pair checks",
            prepare: generate,
        },
        Case {
            id: "mldsa44.sign.hedged",
            description: "ML-DSA-44 hedged signing, staged signing keys and explicit rnd",
            prepare: |p| sign(p, true),
        },
        Case {
            id: "mldsa44.sign.deterministic",
            description: "ML-DSA-44 deterministic signing, staged signing keys and zero rnd",
            prepare: |p| sign(p, false),
        },
    ];
    macro_rules! population {
        ($name:literal, $kind:ident, $description:literal) => {
            out.extend([
                Case {
                    id: concat!("mldsa44.verify.", $name, ".upstream"),
                    description: concat!($description, " / fips204 fresh per signature"),
                    prepare: |p| verify(p, Population::$kind, Backend::Upstream),
                },
                Case {
                    id: concat!("mldsa44.verify.", $name, ".stream"),
                    description: concat!($description, " / stream one matrix entry"),
                    prepare: |p| verify(p, Population::$kind, Backend::Stream),
                },
                Case {
                    id: concat!("mldsa44.verify.", $name, ".prepared"),
                    description: concat!($description, " / prepare once per adjacent key in call"),
                    prepare: |p| verify(p, Population::$kind, Backend::Prepared),
                },
                Case {
                    id: concat!("mldsa44.verify.", $name, ".paired"),
                    description: concat!(
                        $description,
                        " / prepare once per adjacent key with paired SHAKE128"
                    ),
                    prepare: |p| verify(p, Population::$kind, Backend::Paired),
                },
            ]);
        };
    }
    population!("fresh", Fresh, "ML-DSA-44 distinct keys, late invalid");
    population!("one-key", OneKey, "ML-DSA-44 shared key, late invalid");
    population!(
        "mixed-keys",
        MixedKeys,
        "ML-DSA-44 groups of 3 then 1, late invalid"
    );
    population!(
        "early",
        Early,
        "ML-DSA-44 shared key, malformed hint if invalid"
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARAMS: Params = Params {
        batch: 9,
        message_len: 32,
        seed: 1,
        pattern: Pattern::Valid,
        distinct: true,
    };

    #[test]
    fn exact_cohorts_and_patterns() {
        let cases = cases();
        assert_eq!(cases.len(), 19);
        for case in cases {
            for batch in [0, 501] {
                assert!((case.prepare)(&Params { batch, ..PARAMS }).is_err());
            }
            for pattern in [Pattern::Valid, Pattern::Mixed, Pattern::Invalid] {
                for distinct in [true, false] {
                    let p = Params {
                        pattern,
                        distinct,
                        ..PARAMS
                    };
                    let operation = (case.prepare)(&p);
                    if pattern != Pattern::Valid && !case.id.starts_with("mldsa44.verify.") {
                        assert!(operation.is_err());
                        continue;
                    }
                    let mut op = operation.unwrap();
                    assert_eq!(op.operations_per_run(), p.batch);
                    assert!(op.check().is_err());
                    for iteration in 0..2 {
                        let checksum = op.run(iteration);
                        op.check().unwrap();
                        assert!(op.check().is_err(), "stale output for {}", case.id);
                        if case.id.starts_with("mldsa44.verify.") {
                            let expected = (0..p.batch).fold(iteration, |sum, i| {
                                let accepted = pattern == Pattern::Valid
                                    || (pattern == Pattern::Mixed && i % 2 == 0);
                                sum.rotate_left(7) ^ u64::from(accepted)
                            });
                            assert_eq!(checksum, expected, "{}", case.id);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn claim_populations_and_short_inputs() {
        assert_eq!(
            (0..9)
                .map(|i| Population::MixedKeys.key_id(i))
                .collect::<Vec<_>>(),
            [0, 0, 0, 1, 2, 2, 2, 3, 4]
        );
        let short = Params {
            message_len: 0,
            ..PARAMS
        };
        assert!(verify(&short, Population::OneKey, Backend::Stream).is_err());
        let repeated = Params {
            distinct: false,
            ..PARAMS
        };
        assert_eq!(input(&repeated, 0), input(&repeated, 1));
        assert_ne!(input(&PARAMS, 0).0, input(&PARAMS, 1).0);
    }

    // One thread. Timing excludes staging and checks. The N1 signing sample
    // uses fresh fixtures to include the rejection-sampling distribution.
    #[test]
    #[ignore = "native diagnostic, run explicitly with --release --ignored --nocapture"]
    fn native_latency() {
        use std::time::Instant;
        for case in cases() {
            if case.id.contains(".early.") {
                continue;
            }
            let single = case.id.starts_with("mldsa44.sign.");
            let batch = if single { 1 } else { 100 };
            let samples = if single { 512 } else { 32 };
            let mut nanos = Vec::with_capacity(samples);
            for i in 0..samples {
                let p = Params {
                    batch,
                    seed: 1 + i as u64,
                    ..PARAMS
                };
                let mut op = (case.prepare)(&p).unwrap();
                let start = Instant::now();
                black_box(op.run(black_box(i as u64)));
                nanos.push(start.elapsed().as_nanos());
                op.check().unwrap();
            }
            nanos.sort_unstable();
            let rate = (samples * batch) as f64 * 1e9 / nanos.iter().sum::<u128>() as f64;
            eprintln!(
                "{} n={batch} samples={samples} median_ns={} p95_ns={} ops_per_sec={rate:.0}",
                case.id,
                nanos[samples / 2 - 1],
                nanos[(samples * 95).div_ceil(100) - 1]
            );
        }
    }
}
