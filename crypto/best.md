# Preferred measured choices

These are the current choices for the measured workloads, not universal rankings.
All costs below are **100 operations in one update**. FULL includes incoming
keys/signatures/hints and Wire decoding; STAGED excludes input transport and
fixture setup. A staged result is not an end-to-end tariff. See
[all measurements and exact scopes](BENCHMARKS.md).

| Category | Current choice | Whole instructions / 100 | Scope and condition |
|---|---|---:|---|
| Standard ECDSA compatibility | Fresh packed Jacobian/GLV, G12, checked inverse hints | 143.93M | FULL; 100 different SEC1-65 keys and 32-byte digests; no prior key cache |
| Modified ECDSA research | **NMVR, ast96 + checked inverse hints** | **99.22M** | FULL; known-valid cohorts; preferred over HSS pending further review |
| Standard Schnorr | BIP340 batch, Jacobian/GLV window 7, checked P+R coordinates | 98.84M | FULL; 100 different incoming keys and 32-byte messages; all preparation counted; failed aggregates check all rows |
| Ed25519 with fresh keys | Strict individual verification | 213.28M | STAGED; 256-byte messages; fresh prime-order batch validation currently costs more and has a different acceptance policy |
| Authenticated decryption | ChaCha20-Poly1305, packed inputs, paired Poly1305 cohort | 3.87M | FULL; 100 incoming distinct keys and 256-byte bodies; valid cohort; mixed tags favor the scalar-record optimized backend at 3.64M |
| Authenticated decryption with 24-byte nonces | XChaCha20-Poly1305 SIMD4 | 3.18M | STAGED; fresh keys, 256-byte bodies |
| Nonce-misuse-resistant AEAD | AES-128-GCM-SIV, batched derivation | 12.78M | STAGED; fresh keys, 256-byte bodies; a distinct property from ordinary ChaCha/GCM |
| General hashing | BLAKE3 SIMD4 | 0.862M | STAGED; four-message grouping, equal 256-byte messages |
| MAC for a new protocol | Keyed BLAKE3 SIMD4 | 0.783M | STAGED; equal 256-byte messages, fresh supplied keys |
| HMAC compatibility | HMAC-SHA256 | 4.59M | STAGED; fresh distinct keys, 256-byte messages; same-call shared-key version costs 3.60M |
| HKDF user keys | Fixed-size HKDF-SHA256 with public salt prepared once per call | 3.33M | STAGED; 100 distinct IKM32, shared salt32, domain15 + ID32, output32; identical standard outputs |
| User keys for a new protocol | Standard BLAKE3 derive-key, fixed public domain, SIMD4 | 0.653M | STAGED; 100 distinct secret32 + ID32 inputs, output32; different outputs from HKDF; no cached secret state |
| User keys from a uniform master | Standard keyed BLAKE3 | 0.596M | STAGED; one already uniformly random master32 and 100 IDs; a separate PRF contract |
| SHA-256 compatibility | Rolling-schedule SHA-256 | 3.05M | STAGED; 256-byte messages |
| RSA-PSS-3072/e65537 compatibility | Public31 verifier | 536.08M | STAGED; fresh public-key validation and prehashed SHA-256 digests |
| ECDH, one backend key and 100 peers | X25519 with shared final inversion | 189.43M | STAGED; ordinary scalar path costs 202.65M; 32-byte shared secret per peer |
| Fresh HPKE receiver + open | X25519/HKDF-SHA256/ChaCha20-Poly1305, batch conversion | 274.64M | STAGED; 100 fresh contexts, 256-byte bodies; established-session costs are a different workload |
| Post-quantum KEM | ML-KEM-512 / ML-KEM-768 | 170.48M / 256.57M | STAGED; fresh encoded-key import + decapsulation; choose the security parameter required by the protocol |

X25519 remains the standard ECDH choice in the HPKE suite. Batch conversion helps
some complete compositions, but it is not a blanket improvement to every ladder
workload. Likewise, expanded ML-KEM contexts help when one recipient key is reused
inside the call: decapsulation costs 121.97M / 165.11M for 512 / 768. These are
different workloads from 100 fresh keys.

## Why NMVR rather than the fastest HSS row

Our matched research canister measured **99,218,651** instructions for NMVR and
**97,804,515** for HSS: NMVR costs **1.45% more**. Both receive the full nonce
point, scalar and checked inverse; neither uses an earlier public-key cache.
The signature-plus-hint bundle is 128 bytes (`R.x || R.y || s || inverse`).

NMVR weights the equations independently. For fixed nonzero residuals in a
prime-order group, conditioning on the other independent coefficients leaves at
most one accepting value for a selected random coefficient. That is the familiar
randomized-batching argument. HSS derives related coefficients from one shared
value and the signature scalars; that independent-coefficient argument does not
automatically apply. This is our reason to prefer NMVR for further development,
not a completed proof or security audit of this implementation.

Both modified variants are still **positive-input research evaluations**. The
transcript-derived deterministic coefficients and adversarial acceptance need
further review before production use. Standard BIP340 specifies its own complete
batch construction; experimental coefficient policies must remain separately
named. See the [paper review](research/hss-rand-2026.md),
[2026 paper](https://eprint.iacr.org/2026/663),
[randomizer research](https://eprint.iacr.org/2012/582), and
[BIP340 batch specification](https://bips.dev/340/#batch-verification).

Update this file when a newly measured implementation changes a choice. Keep
all variants, failure evidence, artifact identities and detailed numbers in
[BENCHMARKS.md](BENCHMARKS.md).
