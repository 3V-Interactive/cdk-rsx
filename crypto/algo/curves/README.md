# Curve building blocks

This crate provides X25519 and pure Ed25519 through fixed-size keys and borrowed
messages. It has no SDK, IC call, persistence, clock or ambient entropy dependency.
Callers own keys, prepared state, randomness and output buffers.

X25519 accepts every 32-byte coordinate encoding specified by RFC 7748, including
noncanonical representatives and high-bit aliases. Agreement rejects all-zero
output in constant time. Importing private bytes is distinct from HPKE's labeled
DeriveKeyPair operation. Every 32-byte secret input is mathematically valid;
applications supply unpredictable entropy.

Ed25519 signs original message bytes with internal SHA-512. `SigningKey` caches
the public key while expanding the seed per signature. `PreparedSigningKey`
retains the expanded scalar, nonce prefix and bound public bytes. `sign` is the
stateless control including public derivation. Key state is private and owned;
signing follows upstream constant-time scalar arithmetic and owned secret state
uses zeroization on drop.

Strict single verification requires canonical A/R encodings, on-curve and
non-small-order points and S<L. It accepts mixed-order points and checks the
uncofactored equation. `PreparedPublicKey` retains a native width-five NAF table
for **-A** and uses the positive challenge scalar. This distinction preserves
mixed-order behavior. Comparing the decoded R with the computed projective point
avoids a final field inversion without weakening that equation.

The optional `batch` feature enables `PrimeOrderBatch`. Construction adds
prime-subgroup checks for both A and R. This is an explicit different admission
policy; it never silently replaces strict singles. Batch verification uses
upstream deterministic transcript coefficients and allocates upstream scratch.
It returns one whole-batch result. Sequential prepared verification remains
available when exact strict-single acceptance is required.

## Source and backend variants

The copied prepared forks pin curve25519-dalek 4.1.3 and ed25519-dalek 2.2.0, with
BSD-3-Clause licenses. `vendor/*/upstream-source.json`, `exact.patch` and
`PORT-SOURCE.json` retain published/copy provenance. `NEWSTACK.json` and
`newstack.patch` record additional local edits. The workspace markers were removed
to embed these packages. No upstream secret-scalar formula was changed.

These pins are historical optimization references, not the latest releases.
As checked on 2026-10-25, the latest stable curve/x25519/ed25519 Dalek versions
were 5.0.0/3.0.0/3.0.0. x25519-dalek 2.0.1 is the matching pinned X25519 dependency.
Its vendored manifest binds the sibling prepared curve package directly, so an
external consuming application does not need a root Cargo patch. The wrapper's
`NEWSTACK.json` records its published archive, file hashes and manifest-only edit.

Wasm64 defaults to the previously measured serial32 selection, while explicit
word-size and backend overrides remain effective. Choose an explicit pair of
build cfg values for matched comparisons:

| Variant | `curve25519_dalek_backend` | `curve25519_dalek_bits` |
|---|---|---|
| serial32 | `serial` | `32` |
| serial64 | `serial` | `64` |
| fiat32 | `fiat` | `32` |
| fiat64 | `fiat` | `64` |

For example, Cargo rustflags include
`--cfg curve25519_dalek_backend="serial" --cfg curve25519_dalek_bits="32"`.
Use the canonical builder's configuration rather than assuming a shell override
survives it. Capture the effective dependency build-script output for each
artifact. The pointer target and limb word size are independent. Upstream SIMD
backends are Intel-specific and cannot be selected as Wasm SIMD.

## Experimental shared inversion

`experimental-batch-inversion` adds `SecretKey::agree_batch_experimental`.
Each input still executes the existing clamped Montgomery ladder. Only its
projective-to-affine conversion is postponed. A constant-time prefix/reverse
product calculation shares one final inversion, skipping zero denominators
with masks. There is no scalar combination, allocation or replacement ladder.

The caller supplies one initialized `BatchScratch` per item plus outputs and
validity flags. Scratch is cleared before return; zero-DH items return false
and zero output without invalidating their neighbors. Bounds failures occur
before modifying buffers. Scratch contains secret-derived state during a call
and must remain private and synchronous. It is experimental and has no measured
instruction or page saving yet. Fixed-size tiles can bound its footprint.

## Validation scope

Native tests include RFC 7748 agreement and iteration answers, all five pure
RFC 8032 examples, independent OpenSSL signatures, SHA-512 prefix boundaries,
mixed-order/cofactor-only cases, prepared parity, strict errors and batch policy.
`tests/fixture-source.json` identifies the frozen independent vector sources.
The inversion experiment compares every output with scalar multiplication,
including mixed valid/zero-denominator cohorts. Run each supported backend and
both Wasm targets before making target-specific claims. These tests and prior
source reviews are not an external cryptographic audit or new performance
qualification.
