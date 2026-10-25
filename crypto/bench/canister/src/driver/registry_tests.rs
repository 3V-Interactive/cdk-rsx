//! Independently review the registry's logical-work shape at the driver boundary.
//! A full-cohort adapter must not inherit the scalar default and run N times.
use super::{invocation_count, kernel};
use cdk_rsx_crypto_bench_api::{Operation, Params, Pattern};
use std::{collections::BTreeSet, hint::black_box};

// Explicit reviewed IDs, independent of each adapter's reported group size.
// Adding or removing a case requires reviewing its semantic work shape here;
// there is no fixed registry length and no unknown-ID fallback.
const COHORT_CASES: &[&str] = &[
    "aes128-blocks-fresh",
    "aes128-blocks-prepared",
    "aes128gcm-open-fresh",
    "aes128gcm-open-prepared",
    "aes128gcm-seal-fresh",
    "aes128gcm-seal-prepared",
    "aes128gcm-seal-prepared-records",
    "aes128gcmsiv-open-fresh",
    "aes128gcmsiv-open-prepared",
    "aes128gcmsiv-seal-fresh",
    "aes128gcmsiv-seal-prepared",
    "aes128gcmsiv-seal-prepared-records",
    "aes256-blocks-fresh",
    "aes256-blocks-prepared",
    "aes256gcm-open-fresh",
    "aes256gcm-open-prepared",
    "aes256gcm-seal-fresh",
    "aes256gcm-seal-prepared",
    "aes256gcm-seal-prepared-records",
    "aes256gcmsiv-open-fresh",
    "aes256gcmsiv-open-prepared",
    "aes256gcmsiv-seal-fresh",
    "aes256gcmsiv-seal-prepared",
    "aes256gcmsiv-seal-prepared-records",
    "ascon-cxof128",
    "ascon-hash256",
    "ascon-open-fresh",
    "ascon-open-prepared",
    "ascon-open-unrolled",
    "ascon-seal-fresh",
    "ascon-seal-prepared",
    "ascon-seal-prepared-records",
    "ascon-seal-unrolled",
    "ascon-seal-unrolled-records",
    "ascon-xof128",
    "batch.bip340.individual-fresh",
    "batch.bip340.transcript-pippenger-w4",
    "batch.bip340.transcript-pippenger-w5",
    "batch.bip340.transcript-pippenger-w6",
    "batch.bip340.transcript-pippenger-w7",
    "batch.bip340.transcript-straus",
    "batch.bip340.transcript-straus-fallback",
    "batch.bip340.transcript-w5-fallback",
    "batch.ecdsa-explicit-r.individual-fresh",
    "batch.ecdsa-explicit-r.transcript-pippenger-w4",
    "batch.ecdsa-explicit-r.transcript-pippenger-w5",
    "batch.ecdsa-explicit-r.transcript-pippenger-w6",
    "batch.ecdsa-explicit-r.transcript-pippenger-w7",
    "batch.ecdsa-explicit-r.transcript-straus",
    "batch.ecdsa-explicit-r.transcript-straus-fallback",
    "batch.ecdsa-explicit-r.transcript-w5-fallback",
    "blake2s-hash",
    "blake2s-keyed-fresh",
    "blake2s-keyed-prepared",
    "blake3-derive-portable",
    "blake3-derive-selected",
    "blake3-keyed-portable",
    "blake3-keyed-reused",
    "blake3-keyed-selected",
    "blake3-portable",
    "blake3-selected",
    "chacha20-blocks",
    "chacha20-inplace-fresh",
    "chacha20-inplace-prepared",
    "chacha20-reference",
    "chachapoly-open-fresh",
    "chachapoly-open-prepared",
    "chachapoly-seal-fresh",
    "chachapoly-seal-prepared",
    "chachapoly-seal-prepared-records",
    "ed25519.verify.batch-prime-order",
    "ed25519.verify.batch-prime-order.fresh",
    "ed25519.verify.many-strict",
    "fourq.research.agree",
    "fourq.research.public",
    "fourq.research.validate",
    "ghash-blocks",
    "hchacha20",
    "hkdf-sha256-expand-fresh",
    "hkdf-sha256-expand-prepared",
    "hkdf-sha256-extract",
    "hkdf-sha256-full",
    "hmac-sha256-fresh",
    "hmac-sha256-prepared",
    "hmac-sha256-reference",
    "hmac-sha256-verify",
    "hmac-sha512-fresh",
    "hmac-sha512-prepared",
    "hpke.base.session.open.single-context",
    "hpke.base.session.seal.single-context",
    "mlkem512.decapsulate",
    "mlkem512.encapsulate",
    "mlkem512.keygen",
    "mlkem768.decapsulate",
    "mlkem768.encapsulate",
    "mlkem768.keygen",
    "poly1305-fresh",
    "poly1305-prepared",
    "poly1305-verify",
    "polyval-blocks",
    "rsa3072.baseline.fresh.digest",
    "rsa3072.baseline.fresh.message",
    "rsa3072.baseline.prepared.digest",
    "rsa3072.baseline.prepared.message",
    "rsa3072.outer4.fresh.digest",
    "rsa3072.outer4.fresh.message",
    "rsa3072.outer4.prepared.digest",
    "rsa3072.outer4.prepared.message",
    "rsa3072.parse",
    "rsa3072.prepare",
    "secp256k1.ecdsa.batch-inverse",
    "secp256k1.ecdsa.verify-native-hint-cohort",
    "secp256k1.ecdsa.verify-native-hint-decode-once",
    "secp256k1.ecdsa.verify-native-hint-decode-once-tuple-repeat",
    "secp256k1.ecdsa.verify-native-hint-jacobian-cohort",
    "secp256k1.ecdsa.verify-native-hint-jacobian-tuple-repeat",
    "secp256k1.ecdsa.verify-native-hint-jacobian-window8-cohort",
    "secp256k1.ecdsa.verify-native-hint-jacobian-window8-tuple-repeat",
    "secp256k1.ecdsa.verify-native-hint-pipeline",
    "secp256k1.ecdsa.verify-native-hint-pipeline-tuple-repeat",
    "secp256k1.ecdsa.verify-native-hint-pool-baseline-cohort",
    "secp256k1.ecdsa.verify-native-hint-pool-baseline-tuple-repeat",
    "secp256k1.ecdsa.verify-native-hint-pool-borrowed-cohort",
    "secp256k1.ecdsa.verify-native-hint-pool-borrowed-tuple-repeat",
    "secp256k1.ecdsa.verify-native-hint-tuple-repeat",
    "sha256-compress-optimized",
    "sha256-compress-reference",
    "sha256-optimized",
    "sha256-reference",
    "sha256-stream-63",
    "sha512-borrowed",
    "sha512-compress",
    "sha512-reference",
    "symmetric-buffer-copy",
    "x25519.dh.batch-inversion-experimental",
    "x25519.dh.one-local-key.scalar-cohort",
    "xchachapoly-open-fresh",
    "xchachapoly-open-prepared",
    "xchachapoly-seal-fresh",
    "xchachapoly-seal-prepared",
    "xchachapoly-seal-prepared-records",
];

const SCALAR_CASES: &[&str] = &[
    "dhkem.x25519.decap.cached",
    "dhkem.x25519.decap.cold",
    "dhkem.x25519.encap",
    "dhkem.x25519.keygen",
    "dhkem.x25519.recipient.import",
    "ed25519.keygen",
    "ed25519.public.prepare",
    "ed25519.public.validate",
    "ed25519.secret.prepare",
    "ed25519.sign",
    "ed25519.sign.cached-key",
    "ed25519.sign.prepared",
    "ed25519.verify",
    "ed25519.verify.prepared",
    "hpke.base.export",
    "hpke.base.receiver.setup.cached-key",
    "hpke.base.receiver.setup.cold",
    "hpke.base.receiver.setup.prepared",
    "hpke.base.sender.setup",
    "hpke.base.session.open",
    "hpke.base.session.seal",
    "hpke.base.single.open",
    "hpke.base.single.seal",
    "hpke.exported-aead.open",
    "hpke.exported-aead.seal",
    "secp256k1.bip340.keygen",
    "secp256k1.bip340.prepare",
    "secp256k1.bip340.prepare-native",
    "secp256k1.bip340.sign",
    "secp256k1.bip340.sign-context",
    "secp256k1.bip340.verify",
    "secp256k1.bip340.verify-midstate",
    "secp256k1.bip340.verify-native",
    "secp256k1.bip340.verify-native-midstate",
    "secp256k1.bip340.verify-parsed",
    "secp256k1.bip340.verify-prepared",
    "secp256k1.bip340.verify-prepared-midstate",
    "secp256k1.ecdsa.keygen",
    "secp256k1.ecdsa.parse-compressed",
    "secp256k1.ecdsa.parse-uncompressed",
    "secp256k1.ecdsa.prepare",
    "secp256k1.ecdsa.prepare-native",
    "secp256k1.ecdsa.sign",
    "secp256k1.ecdsa.sign-context",
    "secp256k1.ecdsa.verify",
    "secp256k1.ecdsa.verify-chain-inverse",
    "secp256k1.ecdsa.verify-high-s",
    "secp256k1.ecdsa.verify-hint",
    "secp256k1.ecdsa.verify-native",
    "secp256k1.ecdsa.verify-native-hint",
    "secp256k1.ecdsa.verify-native-hint-jacobian",
    "secp256k1.ecdsa.verify-native-hint-jacobian-window8",
    "secp256k1.ecdsa.verify-native-hint-pool-baseline",
    "secp256k1.ecdsa.verify-native-hint-pool-borrowed",
    "secp256k1.ecdsa.verify-native-safegcd",
    "secp256k1.ecdsa.verify-parsed",
    "secp256k1.ecdsa.verify-prepared",
    "secp256k1.ecdsa.verify-prepared-hint",
    "secp256k1.ecdsa.verify-reference",
    "secp256k1.ecdsa.verify-safegcd",
    "secp256k1.experimental.explicit-r",
    "secp256k1.experimental.inverse-encoded",
    "secp256k1.scalar.inverse-chain",
    "secp256k1.scalar.inverse-safegcd",
    "secp256k1.scalar.inverse-stein",
    "x25519.dh",
    "x25519.keygen",
];

fn full_cohort(id: &str) -> Option<bool> {
    match (COHORT_CASES.contains(&id), SCALAR_CASES.contains(&id)) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

struct Recorded<'a> {
    operation: &'a mut dyn Operation,
    invocations: Vec<u64>,
}
impl Operation for Recorded<'_> {
    fn operations_per_run(&self) -> usize { self.operation.operations_per_run() }
    fn run(&mut self, iteration: u64) -> u64 {
        self.invocations.push(iteration);
        black_box(self.operation.run(black_box(iteration)))
    }
    fn check(&mut self) -> Result<(), String> { self.operation.check() }
}

#[test]
fn complete_registry_declares_and_executes_logical_batches_once_per_phase() {
  for batch in [8, 100] {
    let params = Params { message_len: 256, batch, seed: 1, pattern: Pattern::Valid, distinct: true };
    let cases = cdk_rsx_crypto_bench_cases::cases();
    let mut ids = BTreeSet::new();
    let mut grouped = 0;
    let mut scalar = 0;
    for case in cases {
        assert!(ids.insert(case.id), "duplicate case {}", case.id);
        // These adapters deliberately keep one prepared key while varying all
        // records/nonces. Their parameter means distinct keys, not records.
        let inputs = Params { distinct: !case.id.ends_with("-records"), ..params };
        let mut operation = (case.prepare)(&inputs).unwrap_or_else(|error| panic!("{} preparation: {error}", case.id));
        let cohort = full_cohort(case.id).unwrap_or_else(|| panic!("{} needs an explicit, unambiguous work-shape policy", case.id));
        let expected_group = if cohort { grouped += 1; params.batch } else { scalar += 1; 1 };
        assert_eq!(operation.operations_per_run(), expected_group,
            "{}: full-cohort adapters must override the scalar default", case.id);
        let iterations = invocation_count(params.batch, operation.operations_per_run()).unwrap();
        let mut recorded = Recorded { operation: &mut *operation, invocations: Vec::new() };
        for phase in 0..2 {
            let first = (phase * iterations) as u64;
            let mut checksums = vec![0; iterations];
            kernel(&mut recorded, first, &mut checksums);
            assert_eq!(checksums.len() * expected_group, params.batch, "{} checksum shape", case.id);
            recorded.check().unwrap_or_else(|error| panic!("{} phase {phase}: {error}", case.id));
        }
        assert_eq!(recorded.invocations, (0..(2 * iterations) as u64).collect::<Vec<_>>(),
            "{} executes each group exactly once and advances iterations through warmup", case.id);
    }
    let declared: BTreeSet<_> = COHORT_CASES.iter().chain(SCALAR_CASES).copied().collect();
    assert_eq!(declared.len(), COHORT_CASES.len() + SCALAR_CASES.len(), "duplicate policy ID");
    assert_eq!(ids, declared, "every policy must reference a registered case");
    assert_eq!(full_cohort("unknown.algorithm.case"), None);
    eprintln!("Registry work shapes for batch{batch}: {grouped} full-cohort and {scalar} scalar cases");
  }
}
