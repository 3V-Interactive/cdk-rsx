//! Independently review the registry's logical-work shape at the driver boundary.
//! A full-cohort adapter must not inherit the scalar default and run N times.
use super::{invocation_count, kernel};
use cdk_rsx_crypto_bench_api::{Operation, Params, Pattern};
use std::{collections::BTreeSet, hint::black_box};

// Explicit reviewed IDs, independent of each adapter's reported group size.
// Adding or removing a case requires reviewing its semantic work shape here;
// there is no fixed registry length and no unknown-ID fallback.
const COHORT_CASES: &[&str] = &[
    "xwing.keygen",
    "xwing.encapsulate",
    "xwing.decapsulate",
    "xwing.decapsulate.one-seed",
    "xwing.decapsulate.one-key",
    "xwing.decapsulate.prepared",
    "keccak256-baseline",
    "keccak256-scalar",
    "keccak256-fixed",
    "keccak256-simd2",
    "keccak256-simd2-fixed",
    "shake128-840-baseline",
    "shake128-840-scalar",
    "shake128-840-fixed",
    "shake128-840-simd2",
    "shake128-840-simd2-fixed",
    "shake256-64-baseline",
    "shake256-64-scalar",
    "shake256-64-fixed",
    "shake256-64-simd2",
    "shake256-64-simd2-fixed",
    "shake256-16-baseline",
    "shake256-16-scalar",
    "shake256-16-fixed",
    "shake256-16-simd2",
    "shake256-16-simd2-fixed",
    "lean-sphincs.verify",
    "lean-sphincs.verify.fixed",
    "lean-sphincs.verify.paired",
    "lean-sphincs.verify.early",
    "lean-xmss.verify.paired",
    "slhdsa-shake-128s.verify.paired",
    "mldsa44.keygen",
    "mldsa44.sign.hedged",
    "mldsa44.sign.deterministic",
    "mldsa44.verify.fresh.upstream",
    "mldsa44.verify.fresh.stream",
    "mldsa44.verify.fresh.prepared",
    "mldsa44.verify.fresh.paired",
    "mldsa44.verify.one-key.upstream",
    "mldsa44.verify.one-key.stream",
    "mldsa44.verify.one-key.prepared",
    "mldsa44.verify.one-key.paired",
    "mldsa44.verify.mixed-keys.upstream",
    "mldsa44.verify.mixed-keys.stream",
    "mldsa44.verify.mixed-keys.prepared",
    "mldsa44.verify.mixed-keys.paired",
    "mldsa44.verify.early.upstream",
    "mldsa44.verify.early.stream",
    "mldsa44.verify.early.prepared",
    "mldsa44.verify.early.paired",
    "sha256-stream-cohort",
    "sha256-sms4-stream-cohort",
    "sha256-cert-empty-stream-cohort",
    "sha256-cert-fork-stream-cohort",
    "sha256-cert-labeled-stream-cohort",
    "sha256-cert-leaf32-stream-cohort",
    "sha256-cert-empty-sms4-stream-cohort",
    "sha256-cert-fork-sms4-stream-cohort",
    "sha256-cert-labeled-sms4-stream-cohort",
    "sha256-cert-leaf32-sms4-stream-cohort",
    "sha256-sms4-cohort",
    "sha256-compress-sms4-cohort",
    "sha256-cert-empty-sms4-cohort",
    "sha256-cert-fork-sms4-cohort",
    "sha256-cert-labeled-sms4-cohort",
    "sha256-cert-leaf32-sms4-cohort",
    "sha256-scalar-cohort",
    "sha256-simd4",
    "sha256-compress-scalar-cohort",
    "sha256-compress-simd4",
    "sha256-cert-empty-scalar-cohort",
    "sha256-cert-empty-simd4",
    "sha256-cert-fork-scalar-cohort",
    "sha256-cert-fork-simd4",
    "sha256-cert-labeled-scalar-cohort",
    "sha256-cert-labeled-simd4",
    "sha256-cert-leaf32-scalar-cohort",
    "sha256-cert-leaf32-simd4",
    #[cfg(feature = "mlkem-simd128")]
    "mlkem512.simd128-keygen",
    #[cfg(feature = "mlkem-simd128")]
    "mlkem768.simd128-keygen",
    #[cfg(feature = "mlkem-simd128")]
    "mlkem512.simd128-encapsulate-fresh-key",
    #[cfg(feature = "mlkem-simd128")]
    "mlkem768.simd128-encapsulate-fresh-key",
    #[cfg(feature = "mlkem-simd128")]
    "mlkem512.simd128-decapsulate-fresh-key",
    #[cfg(feature = "mlkem-simd128")]
    "mlkem768.simd128-decapsulate-fresh-key",
    #[cfg(feature = "mlkem-simd128")]
    "mlkem512.simd128-encapsulate-expanded-same-call-key",
    #[cfg(feature = "mlkem-simd128")]
    "mlkem768.simd128-encapsulate-expanded-same-call-key",
    #[cfg(feature = "mlkem-simd128")]
    "mlkem512.simd128-decapsulate-expanded-same-call-key",
    #[cfg(feature = "mlkem-simd128")]
    "mlkem768.simd128-decapsulate-expanded-same-call-key",
    "lightsaber-keygen-scalar-schoolbook-fresh",
    "lightsaber-keygen-simd-schoolbook-fresh",
    "lightsaber-keygen-simd-karatsuba-fresh",
    "lightsaber-keygen-simd-toom4-fresh",
    "lightsaber-encapsulate-scalar-schoolbook-fresh",
    "lightsaber-encapsulate-simd-schoolbook-fresh",
    "lightsaber-encapsulate-simd-karatsuba-fresh",
    "lightsaber-encapsulate-simd-toom4-fresh",
    "lightsaber-decapsulate-scalar-schoolbook-fresh",
    "lightsaber-decapsulate-simd-schoolbook-fresh",
    "lightsaber-decapsulate-simd-karatsuba-fresh",
    "lightsaber-decapsulate-simd-toom4-fresh",
    "saber-keygen-scalar-schoolbook-fresh",
    "saber-keygen-simd-schoolbook-fresh",
    "saber-keygen-simd-karatsuba-fresh",
    "saber-keygen-simd-toom4-fresh",
    "saber-encapsulate-scalar-schoolbook-fresh",
    "saber-encapsulate-simd-schoolbook-fresh",
    "saber-encapsulate-simd-karatsuba-fresh",
    "saber-encapsulate-simd-toom4-fresh",
    "saber-decapsulate-scalar-schoolbook-fresh",
    "saber-decapsulate-simd-schoolbook-fresh",
    "saber-decapsulate-simd-karatsuba-fresh",
    "saber-decapsulate-simd-toom4-fresh",
    "saber-polynomial-scalar-schoolbook",
    "saber-polynomial-simd-schoolbook",
    "saber-polynomial-simd-karatsuba",
    "saber-polynomial-simd-toom4",
    #[cfg(feature = "x25519-simd128")]
    "x25519.dh.independent.fresh-call.simd-control.scalar",
    #[cfg(feature = "x25519-simd128")]
    "x25519.dh.independent.fresh-call.simd-control.global-inverse",
    #[cfg(feature = "x25519-simd128")]
    "x25519.dh.independent.fresh-call.simd128.per-four-inverse",
    #[cfg(feature = "x25519-simd128")]
    "x25519.dh.independent.fresh-call.simd128.global-inverse",
    #[cfg(feature = "x25519-simd128")]
    "x25519.dh.one-local-key.fresh-call.simd-control.scalar",
    #[cfg(feature = "x25519-simd128")]
    "x25519.dh.one-local-key.fresh-call.simd-control.global-inverse",
    #[cfg(feature = "x25519-simd128")]
    "x25519.dh.one-local-key.fresh-call.simd128.per-four-inverse",
    #[cfg(feature = "x25519-simd128")]
    "x25519.dh.one-local-key.fresh-call.simd128.global-inverse",
    #[cfg(feature = "x25519-simd128")]
    "dhkem.x25519.encap.fresh-call.simd128",
    #[cfg(feature = "x25519-simd128")]
    "dhkem.x25519.decap.fresh-call.simd128",
    #[cfg(feature = "x25519-simd128")]
    "hpke.base.sender.setup.fresh-call.simd128",
    #[cfg(feature = "x25519-simd128")]
    "hpke.base.receiver.setup.fresh-call.simd128",
    #[cfg(feature = "x25519-simd128")]
    "hpke.base.single.seal.fresh-call.simd128",
    #[cfg(feature = "x25519-simd128")]
    "hpke.base.single.open.fresh-call.simd128",
    "secp256k1.ecdsa.fresh-simd4-fixed-g12-33",
    "secp256k1.ecdsa.fresh-simd4-fixed-g12-65",
    "secp256k1.ecdsa.fresh-simd4-dense-g12-33",
    "secp256k1.ecdsa.fresh-simd4-dense-g12-65",
    #[cfg(feature = "ed25519-simd128")]
    "ed25519.verify.strict-fresh.scalar-cohort",
    #[cfg(feature = "ed25519-simd128")]
    "ed25519.verify.strict-fresh.simd128x4",
    #[cfg(feature = "ed25519-simd128")]
    "ed25519.verify.strict-fresh.simd128-dense",
    "user-key.blake3-derive.distinct-secret.domain-in-call-direct-parts-simd4",
    "user-key.blake3-derive.distinct-secret.domain-in-call-generic-paired-simd4",
    "user-key.blake3-derive.shared-master.domain-in-call-direct-parts-simd4",
    "user-key.blake3-derive.shared-master.domain-in-call-generic-paired-simd4",
    "user-key.blake3-derive.shared-master.generic-paired-simd4",
    "user-key.blake3-derive.shared-master.direct-parts-simd4",
    "user-key.blake3-derive.distinct-secret.generic-paired-simd4",
    "user-key.blake3-derive.distinct-secret.direct-parts-simd4",
    "user-key.blake3-derive.distinct-secret.fresh-context",
    "user-key.blake3-derive.distinct-secret.domain-in-call",
    "user-key.blake3-derive.distinct-secret.domain-in-call-simd4",
    "user-key.blake3-derive.distinct-secret.fixed-public-domain",
    "user-key.blake3-derive.distinct-secret.fixed-public-domain-simd4",
    "user-key.blake3-derive.shared-master.fresh-context",
    "user-key.blake3-derive.shared-master.domain-in-call",
    "user-key.blake3-derive.shared-master.domain-in-call-simd4",
    "user-key.blake3-derive.shared-master.fixed-public-domain",
    "user-key.blake3-derive.shared-master.fixed-public-domain-simd4",
    "aes128-blocks-fresh",
    "aes128-blocks-prepared",
    "aes128gcm-open-fresh",
    "aes128gcm-open-prepared",
    "aes128gcm-open-prepared64-fresh",
    "aes128gcm-open-prepared64-prepared",
    "aes128gcm-seal-fresh",
    "aes128gcm-seal-prepared",
    "aes128gcm-seal-prepared-records",
    "aes128gcm-seal-prepared64-fresh",
    "aes128gcm-seal-prepared64-prepared",
    "aes128gcm-seal-prepared64-records",
    "aes128gcm-seal-reference-records",
    "aes128gcmsiv-open-batched-fresh",
    "aes128gcmsiv-open-batched-prepared",
    "aes128gcmsiv-open-fresh",
    "aes128gcmsiv-open-prepared",
    "aes128gcmsiv-seal-batched-fresh",
    "aes128gcmsiv-seal-batched-prepared",
    "aes128gcmsiv-seal-batched-records",
    "aes128gcmsiv-seal-fresh",
    "aes128gcmsiv-seal-prepared",
    "aes128gcmsiv-seal-prepared-records",
    "aes128gcmsiv-seal-reference-records",
    "aes256-blocks-fresh",
    "aes256-blocks-prepared",
    "aes256gcm-open-fresh",
    "aes256gcm-open-prepared",
    "aes256gcm-open-prepared64-fresh",
    "aes256gcm-open-prepared64-prepared",
    "aes256gcm-seal-fresh",
    "aes256gcm-seal-prepared",
    "aes256gcm-seal-prepared-records",
    "aes256gcm-seal-prepared64-fresh",
    "aes256gcm-seal-prepared64-prepared",
    "aes256gcm-seal-prepared64-records",
    "aes256gcm-seal-reference-records",
    "aes256gcmsiv-open-batched-fresh",
    "aes256gcmsiv-open-batched-prepared",
    "aes256gcmsiv-open-fresh",
    "aes256gcmsiv-open-prepared",
    "aes256gcmsiv-seal-batched-fresh",
    "aes256gcmsiv-seal-batched-prepared",
    "aes256gcmsiv-seal-batched-records",
    "aes256gcmsiv-seal-fresh",
    "aes256gcmsiv-seal-prepared",
    "aes256gcmsiv-seal-prepared-records",
    "aes256gcmsiv-seal-reference-records",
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
    "batch.bip340.transcript-glv-pippenger-w5",
    "batch.bip340.transcript-glv-pippenger-w6",
    "batch.bip340.transcript-glv-pippenger-w7",
    "batch.bip340.transcript-glv-pippenger-w8",
    "batch.bip340.transcript-jacobian-glv-pippenger-w7",
    "batch.bip340.transcript-jacobian-glv-pippenger-w8",
    "batch.bip340.transcript-jacobian-pippenger-w6",
    "batch.bip340.transcript-jacobian-pippenger-w7",
    "batch.bip340.transcript-pippenger-w4",
    "batch.bip340.transcript-pippenger-w5",
    "batch.bip340.transcript-pippenger-w6",
    "batch.bip340.transcript-pippenger-w7",
    "batch.bip340.transcript-signed-pippenger-w4",
    "batch.bip340.transcript-signed-pippenger-w5",
    "batch.bip340.transcript-signed-pippenger-w6",
    "batch.bip340.transcript-signed-pippenger-w7",
    "batch.bip340.transcript-straus",
    "batch.bip340.transcript-straus-fallback",
    "batch.bip340.transcript-w5-fallback",
    "batch.ecdsa-explicit-r.individual-fresh",
    "batch.ecdsa-explicit-r.transcript-glv-pippenger-w5",
    "batch.ecdsa-explicit-r.transcript-glv-pippenger-w6",
    "batch.ecdsa-explicit-r.transcript-glv-pippenger-w7",
    "batch.ecdsa-explicit-r.transcript-glv-pippenger-w8",
    "batch.ecdsa-explicit-r.transcript-jacobian-glv-pippenger-w7",
    "batch.ecdsa-explicit-r.transcript-jacobian-glv-pippenger-w8",
    "batch.ecdsa-explicit-r.transcript-jacobian-pippenger-w6",
    "batch.ecdsa-explicit-r.transcript-jacobian-pippenger-w7",
    "batch.ecdsa-explicit-r.transcript-pippenger-w4",
    "batch.ecdsa-explicit-r.transcript-pippenger-w5",
    "batch.ecdsa-explicit-r.transcript-pippenger-w6",
    "batch.ecdsa-explicit-r.transcript-pippenger-w7",
    "batch.ecdsa-explicit-r.transcript-signed-pippenger-w4",
    "batch.ecdsa-explicit-r.transcript-signed-pippenger-w5",
    "batch.ecdsa-explicit-r.transcript-signed-pippenger-w6",
    "batch.ecdsa-explicit-r.transcript-signed-pippenger-w7",
    "batch.ecdsa-explicit-r.transcript-straus",
    "batch.ecdsa-explicit-r.transcript-straus-fallback",
    "batch.ecdsa-explicit-r.transcript-w5-fallback",
    "blake2s-direct-scalar",
    "blake2s-hash",
    "blake2s-keyed-direct-prepared",
    "blake2s-keyed-direct-scalar",
    "blake2s-keyed-fresh",
    "blake2s-keyed-prepared",
    "blake2s-keyed-simd4",
    "blake2s-keyed-simd4-prepared",
    "blake2s-simd4",
    "blake3-derive-direct-portable",
    "blake3-derive-direct-selected",
    "blake3-derive-portable",
    "blake3-derive-selected",
    "blake3-derive-simd4-prepared",
    "blake3-direct-portable",
    "blake3-direct-selected",
    "blake3-keyed-direct-portable",
    "blake3-keyed-direct-selected",
    "blake3-keyed-portable",
    "blake3-keyed-reused",
    "blake3-keyed-selected",
    "blake3-keyed-simd4",
    "blake3-portable",
    "blake3-selected",
    "blake3-simd4",
    "chacha20-blocks",
    "chacha20-inplace-fresh",
    "chacha20-inplace-prepared",
    "chacha20-reference",
    "chacha20-simd-fresh",
    "chacha20-simd-prepared",
    "chacha20-simd4-fresh",
    "chacha20-simd4-prepared",
    "chacha20-words-fresh",
    "chacha20-words-prepared",
    "chachapoly-open-cohort-reference-distinct",
    "chachapoly-open-cohort-reference-one-key",
    "chachapoly-open-cohort-simd4-distinct",
    "chachapoly-open-cohort-simd4-one-key",
    "chachapoly-open-cohort-simd4poly2-distinct",
    "chachapoly-open-cohort-simd4poly2-one-key",
    "chachapoly-open-fresh",
    "chachapoly-open-prepared",
    "chachapoly-seal-fresh",
    "chachapoly-seal-prepared",
    "chachapoly-seal-prepared-records",
    "chachapoly-wide-simd-open-fresh",
    "chachapoly-wide-simd-seal-fresh",
    "chachapoly-wide-simd-seal-records",
    "chachapoly-wide-simd4-open-fresh",
    "chachapoly-wide-simd4-seal-fresh",
    "chachapoly-wide-simd4-seal-records",
    "chachapoly-wide-words-open-fresh",
    "chachapoly-wide-words-seal-fresh",
    "chachapoly-wide-words-seal-records",
    "dhkem.x25519.encap.fresh-call.batch-experimental",
    "dhkem.x25519.encap.fresh-call.scalar-cohort",
    "ed25519.verify.batch-prime-order",
    "ed25519.verify.batch-prime-order.fresh",
    "ed25519.verify.batch-prime-order.fresh.affine-w5",
    "ed25519.verify.batch-prime-order.fresh.affine-w6",
    "ed25519.verify.batch-prime-order.fresh.affine-w7",
    "ed25519.verify.batch-prime-order.fresh.fallback",
    "ed25519.verify.many-strict",
    "fourq.research.agree",
    "fourq.research.public",
    "fourq.research.validate",
    "ghash-blocks",
    "ghash-blocks-prepared64-fresh",
    "ghash-blocks-prepared64-prepared",
    "hchacha20",
    "hchacha20-simd",
    "hkdf-sha256-expand-bulk-prk-fresh",
    "hkdf-sha256-expand-bulk-prk-reused",
    "hkdf-sha256-expand-fresh",
    "hkdf-sha256-expand-prepared",
    "hkdf-sha256-extract",
    "hkdf-sha256-extract-no-salt",
    "hkdf-sha256-extract-no-salt-reference",
    "hkdf-sha256-full",
    "hkdf-sha256-full-bulk-salt",
    "hkdf-sha256-user-key-distinct-full",
    "hkdf-sha256-user-key-distinct-salt-reused",
    "hkdf-sha256-user-key-master-full",
    "hkdf-sha256-user-key-master-reused",
    "hmac-sha256-bulk-key-fresh",
    "hmac-sha256-bulk-key-reused",
    "hmac-sha256-fresh",
    "hmac-sha256-prepared",
    "hmac-sha256-reference",
    "hmac-sha256-verify",
    "hmac-sha512-bulk-key-fresh",
    "hmac-sha512-bulk-key-reused",
    "hmac-sha512-fresh",
    "hmac-sha512-prepared",
    "hmac-sha512-reference",
    "hpke.base.receiver.setup.epoch-key-in-call.batch-experimental",
    "hpke.base.receiver.setup.epoch-key-in-call.scalar-cohort",
    "hpke.base.receiver.setup.fresh-call.batch-experimental",
    "hpke.base.receiver.setup.fresh-call.scalar-cohort",
    "hpke.base.sender.setup.fresh-call.batch-experimental",
    "hpke.base.sender.setup.fresh-call.scalar-cohort",
    "hpke.base.session.open.single-context",
    "hpke.base.session.seal.single-context",
    "hpke.base.single.open.fresh-call.batch-experimental",
    "hpke.base.single.open.fresh-call.scalar-cohort",
    "hpke.base.single.seal.fresh-call.batch-experimental",
    "hpke.base.single.seal.fresh-call.scalar-cohort",
    "mlkem512.decapsulate",
    "mlkem512.decapsulate-expanded-same-call-key",
    "mlkem512.decapsulate-fresh-key",
    "mlkem512.decapsulate-same-call-key",
    "mlkem512.encapsulate",
    "mlkem512.encapsulate-expanded-same-call-key",
    "mlkem512.encapsulate-fresh-key",
    "mlkem512.encapsulate-same-call-key",
    "mlkem512.keygen",
    "mlkem512.public-key-decode",
    "mlkem512.secret-key-decode",
    "mlkem768.decapsulate",
    "mlkem768.decapsulate-expanded-same-call-key",
    "mlkem768.decapsulate-fresh-key",
    "mlkem768.decapsulate-same-call-key",
    "mlkem768.encapsulate",
    "mlkem768.encapsulate-expanded-same-call-key",
    "mlkem768.encapsulate-fresh-key",
    "mlkem768.encapsulate-same-call-key",
    "mlkem768.keygen",
    "mlkem768.public-key-decode",
    "mlkem768.secret-key-decode",
    "poly1305-fresh",
    "poly1305-prepared",
    "poly1305-verify",
    "poly1305-wide-fresh",
    "poly1305-wide-prepared",
    "poly1305-wide-verify",
    "polyval-blocks",
    "polyval-blocks-prepared64-fresh",
    "polyval-blocks-prepared64-prepared",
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
    "rsa3072.public31-compact.fresh.digest",
    "rsa3072.public31-compact.fresh.message",
    "rsa3072.public31-compact.within-call-key.digest",
    "rsa3072.public31-compact.within-call-key.message",
    "rsa3072.public31.fresh.digest",
    "rsa3072.public31.fresh.message",
    "rsa3072.public31.prepared.digest",
    "rsa3072.public31.prepared.message",
    "rsa3072.public31.within-call-key.digest",
    "rsa3072.public31.within-call-key.message",
    "secp256k1.ecdsa.batch-inverse",
    "secp256k1.ecdsa.fresh-hint-direct",
    "secp256k1.ecdsa.fresh-hint-direct-decode-once",
    "secp256k1.ecdsa.fresh-hint-direct.uncompressed",
    "secp256k1.ecdsa.fresh-hint-jacobian",
    "secp256k1.ecdsa.fresh-hint-jacobian-pipeline",
    "secp256k1.ecdsa.fresh-hint-jacobian-pipeline.uncompressed",
    "secp256k1.ecdsa.fresh-hint-jacobian.uncompressed",
    "secp256k1.ecdsa.fresh-hint-native",
    "secp256k1.ecdsa.fresh-hint-native-pipeline",
    "secp256k1.ecdsa.fresh-hint-window8",
    "secp256k1.ecdsa.fresh-hint-window8-pipeline",
    "secp256k1.ecdsa.fresh-hint-window8-pipeline.uncompressed",
    "secp256k1.ecdsa.fresh-hint-window8.uncompressed",
    "secp256k1.ecdsa.fresh-packed-gwindow10-33",
    "secp256k1.ecdsa.fresh-packed-gwindow10-65",
    "secp256k1.ecdsa.fresh-packed-gwindow12-33",
    "secp256k1.ecdsa.fresh-packed-gwindow12-65",
    #[cfg(feature = "generator-window14")]
    "secp256k1.ecdsa.fresh-packed-gwindow14-33",
    #[cfg(feature = "generator-window14")]
    "secp256k1.ecdsa.fresh-packed-gwindow14-65",
    "secp256k1.ecdsa.fresh-packed-gwindow8-33",
    "secp256k1.ecdsa.fresh-packed-gwindow8-65",
    "secp256k1.ecdsa.verify-fresh-hint-batch-tables-jacobian-33",
    "secp256k1.ecdsa.verify-fresh-hint-batch-tables-jacobian-65",
    "secp256k1.ecdsa.verify-fresh-hint-batch-tables-native-33",
    "secp256k1.ecdsa.verify-fresh-hint-batch-tables-native-65",
    "secp256k1.ecdsa.verify-fresh-hint-batch-tables-window8-33",
    "secp256k1.ecdsa.verify-fresh-hint-batch-tables-window8-65",
    "secp256k1.ecdsa.verify-fresh-hint-packed-q3-g8-33",
    "secp256k1.ecdsa.verify-fresh-hint-packed-q3-g8-65",
    "secp256k1.ecdsa.verify-fresh-hint-packed-q4-g8-33",
    "secp256k1.ecdsa.verify-fresh-hint-packed-q4-g8-65",
    "secp256k1.ecdsa.verify-fresh-hint-packed-q5-g8-33",
    "secp256k1.ecdsa.verify-fresh-hint-packed-q5-g8-65",
    "secp256k1.ecdsa.verify-fresh-hint-packed-q6-g8-33",
    "secp256k1.ecdsa.verify-fresh-hint-packed-q6-g8-65",
    "secp256k1.ecdsa.verify-fresh-hint-per-key-window8-33",
    "secp256k1.ecdsa.verify-fresh-hint-per-key-window8-65",
    "secp256k1.ecdsa.verify-fresh-hint-projective-33",
    "secp256k1.ecdsa.verify-fresh-hint-projective-65",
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
    "sha512-compress-reference",
    "sha512-reference",
    "symmetric-buffer-copy",
    "x25519.dh.batch-inversion-experimental",
    "x25519.dh.independent.fresh-call.batch-experimental",
    "x25519.dh.independent.fresh-call.scalar-cohort",
    "x25519.dh.one-local-key.fresh-call.batch-inversion-experimental",
    "x25519.dh.one-local-key.fresh-call.scalar-cohort",
    "x25519.dh.one-local-key.scalar-cohort",
    "x25519.keygen.independent.fresh-call.batch-experimental",
    "x25519.keygen.independent.fresh-call.scalar-cohort",
    "xchachapoly-open-fresh",
    "xchachapoly-open-prepared",
    "xchachapoly-seal-fresh",
    "xchachapoly-seal-prepared",
    "xchachapoly-seal-prepared-records",
    "xchachapoly-wide-simd-open-fresh",
    "xchachapoly-wide-simd-seal-fresh",
    "xchachapoly-wide-simd-seal-records",
    "xchachapoly-wide-simd4-open-fresh",
    "xchachapoly-wide-simd4-seal-fresh",
    "xchachapoly-wide-simd4-seal-records",
    "xchachapoly-wide-words-open-fresh",
    "xchachapoly-wide-words-seal-fresh",
    "xchachapoly-wide-words-seal-records",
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
    fn operations_per_run(&self) -> usize {
        self.operation.operations_per_run()
    }
    fn run(&mut self, iteration: u64) -> u64 {
        self.invocations.push(iteration);
        black_box(self.operation.run(black_box(iteration)))
    }
    fn check(&mut self) -> Result<(), String> {
        self.operation.check()
    }
}

#[test]
fn complete_registry_declares_and_executes_logical_batches_once_per_phase() {
    for batch in [8, 100] {
        let params = Params {
            message_len: 256,
            batch,
            seed: 1,
            pattern: Pattern::Valid,
            distinct: true,
        };
        let cases = cdk_rsx_crypto_bench_cases::cases();
        let mut ids = BTreeSet::new();
        let mut grouped = 0;
        let mut scalar = 0;
        for case in cases {
            assert!(ids.insert(case.id), "duplicate case {}", case.id);
            // These adapters deliberately keep one prepared key while varying all
            // records/nonces. Their parameter means distinct keys, not records.
            let shared_key = case.id.ends_with("-records")
                || (case.id.starts_with("rsa3072.") && case.id.contains(".within-call-key."))
                || (case.id.starts_with("chachapoly-open-cohort-")
                    && case.id.ends_with("-one-key"));
            // These controls each have one public known answer. Repeat it for
            // both registry batches, checking every signature in the cohort.
            let kat_size = match case.id {
                "lean-xmss.verify.paired" => Some(36),
                "slhdsa-shake-128s.verify.paired" => Some(6408),
                _ => None,
            };
            let inputs = Params {
                distinct: !shared_key && kat_size.is_none(),
                message_len: if let Some(size) = kat_size {
                    size
                } else if case.id.starts_with("keccak256-") || case.id.starts_with("shake") {
                    64
                } else if case.id.starts_with("lean-sphincs.") {
                    36
                } else if case.id.starts_with("saber-polynomial-") {
                    512
                } else if case.id.starts_with("mlkem")
                    || case.id.starts_with("xwing.")
                    || case.id.starts_with("lightsaber-")
                    || case.id.starts_with("saber-")
                {
                    32
                } else if case.id.starts_with("hkdf-sha256-user-key-")
                    || case.id.starts_with("user-key.")
                {
                    32
                } else {
                    params.message_len
                },
                ..params
            };
            let mut operation = (case.prepare)(&inputs)
                .unwrap_or_else(|error| panic!("{} preparation: {error}", case.id));
            let cohort = full_cohort(case.id).unwrap_or_else(|| {
                panic!(
                    "{} needs an explicit, unambiguous work-shape policy",
                    case.id
                )
            });
            let expected_group = if cohort {
                grouped += 1;
                params.batch
            } else {
                scalar += 1;
                1
            };
            assert_eq!(
                operation.operations_per_run(),
                expected_group,
                "{}: full-cohort adapters must override the scalar default",
                case.id
            );
            let iterations =
                invocation_count(params.batch, operation.operations_per_run()).unwrap();
            let mut recorded = Recorded {
                operation: &mut *operation,
                invocations: Vec::new(),
            };
            for phase in 0..2 {
                let first = (phase * iterations) as u64;
                let mut checksums = vec![0; iterations];
                kernel(&mut recorded, first, &mut checksums);
                assert_eq!(
                    checksums.len() * expected_group,
                    params.batch,
                    "{} checksum shape",
                    case.id
                );
                recorded
                    .check()
                    .unwrap_or_else(|error| panic!("{} phase {phase}: {error}", case.id));
            }
            assert_eq!(
                recorded.invocations,
                (0..(2 * iterations) as u64).collect::<Vec<_>>(),
                "{} executes each group exactly once and advances iterations through warmup",
                case.id
            );
        }
        let declared: BTreeSet<_> = COHORT_CASES.iter().chain(SCALAR_CASES).copied().collect();
        assert_eq!(
            declared.len(),
            COHORT_CASES.len() + SCALAR_CASES.len(),
            "duplicate policy ID"
        );
        assert_eq!(
            ids, declared,
            "every policy must reference a registered case"
        );
        assert_eq!(full_cohort("unknown.algorithm.case"), None);
        eprintln!(
            "Registry work shapes for batch{batch}: {grouped} full-cohort and {scalar} scalar cases"
        );
    }
}
