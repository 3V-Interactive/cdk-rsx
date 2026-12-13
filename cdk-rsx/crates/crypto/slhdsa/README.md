# SLH-DSA-SHAKE-128s verification

This allocation-free crate checks **pure** SLH-DSA-SHAKE-128s signatures under
[FIPS 205](https://doi.org/10.6028/NIST.FIPS.205). It has no signing, randomness,
prehash, IC or persistent state interface. It is an implementation under test
and has not had an independent audit.

Import an authenticated 32-byte public key with `PublicKey::from_bytes`. Call
`verify(message, context, signature)` with the original message, a context of
0 to 255 bytes and a 7,856-byte signature. An invalid length or failed check
returns false. The context can be empty. Every verification input is public.
The result does not establish key ownership, authorization or freshness.

The fixed-size path borrows signature nodes directly and hashes 64-byte chain
and 80-byte tree inputs using the SDK hash family. `verify_paired` pairs
adjacent FORS trees and schedules independent WOTS+ steps half a schedule
apart. A chain occupies at most 15 positions. The 32 message digits leave a
checksum c in 0 through 480. Including the three checksum digits, there are
c + 45 − sum_hex_digits(c) remaining steps, at least 45. The two lanes always
work on different chains. Each chain keeps its own step counter and node,
even across the midpoint. An odd total needs one scalar tail. The schedule
occupies 525 bytes. Lengths and selection depend only on public inputs.
Both implementations reconstruct all 14 FORS roots and seven XMSS layers and
compare the complete 16-byte root. The largest explicit array of nodes is
35 × 16 bytes. That excludes the hash state, stack frames and compiler spills.

## Source and verification

The verifier implements FIPS 205 directly. It uses RustCrypto SHA3 0.10.9
(MIT or Apache-2.0) for streaming SHAKE256 and the [hash family](../hash/README.md)
for short inputs. The independent test and benchmark control is
[`fips205` 0.5.0](https://crates.io/crates/fips205/0.5.0) with only
`slh-dsa-shake-128s` enabled, MIT or Apache-2.0, upstream revision
`9199add82e2b647c908e416c4c7ece2c92112ae2`, crate SHA-256
`4a5a5dcc490a93ad15deabf0534af8b2b6e9d20e01e8066f6fcba4da7e316100`.
No upstream implementation files are copied.

[Verification vectors](tests/vectors/sigver.json) contain the public fields
of all 14 cases in group 25 of the [NIST ACVP sample](https://github.com/usnistgov/ACVP-Server/blob/c719d09ba78c58c8a2083f0967c23fafb2e088bc/gen-val/json-files/SLH-DSA-sigVer-FIPS205/internalProjection.json).
The source SHA-256 is `fc63f0985992bad1e68d24a74b3eec2b82199b4a94b06ba7195b61c44ec092d0`.
Keep tcId, pk, message, context, signature and testPassed in that order.
[Tests](tests/verify.rs) check both paths, the registry control, altered
signature components, incorrect contexts and off-by-one lengths.
