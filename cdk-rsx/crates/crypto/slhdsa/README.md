# SLH-DSA-SHAKE-128s

This allocation-free `no_std` crate verifies **pure** SLH-DSA-SHAKE-128s under
[FIPS 205](https://doi.org/10.6028/NIST.FIPS.205). The optional `signing`
feature adds key generation and signing. Neither configuration uses an OS RNG,
prehash, IC API or persistent state. No independent audit, compiled side-channel
review or FIPS validation is claimed.

## Verify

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
work on different chains. Two cursors advance by runs, reusing the hash
inputs until one chain changes. Each chain keeps its own step counter and
node, even across the midpoint. An odd total needs one scalar tail. The
35 step counters replace a per-step schedule. Lengths and selection depend
only on public inputs.
Both implementations reconstruct all 14 FORS roots and seven XMSS layers and
compare the complete 16-byte root. The largest explicit array of nodes is
35 × 16 bytes. That excludes the hash state, stack frames and compiler spills.

## Generate keys and sign

With `features = ["signing"]`, supply 48 independent uniform bytes from a
cryptographically secure RNG as `SK.seed || SK.prf || PK.seed`. Each field
is 16 bytes. Supply another 16 fresh independent uniform bytes for each
hedged signature. The deterministic variant uses `PK.seed` as `opt_rand`.
Passing zeroes to `sign` selects those exact bytes.

```rust
use cdk_rsx_crypto_slhdsa::{Error, keygen_from_seed};

fn roundtrip(seed: &[u8; 48], rnd: &[u8; 16], message: &[u8]) -> Result<(), Error> {
    let pair = keygen_from_seed(seed);
    let sig = pair.secret.sign(message, b"example-v1", rnd)?;
    assert!(pair.public.verify(message, b"example-v1", &sig));
    let sig = pair.secret.sign_deterministic(message, b"example-v1")?;
    assert!(pair.public.verify_paired(message, b"example-v1", &sig));
    Ok(())
}
```

`SigningKey::from_seed` reconstructs the root and checks the entire expected
public key. `SigningKey::from_expanded_bytes` additionally checks the embedded
public key in the 64-byte `SK.seed || SK.prf || PK.seed || PK.root` encoding.
Both require the work of key generation for a valid key. Authenticate stored
secret bytes separately. Changing `SK.prf` alone leaves the public key unchanged.

The backend zeroizes secret keys, the key generation seed adapter and signing
randomness on drop. `to_expanded_bytes` returns a zeroizing buffer. The caller
must protect and erase its inputs and any copies. Erasure cannot cover all
compiler temporaries, spills or interrupted executions.

## Source and verification

The verifier implements FIPS 205 directly. It uses RustCrypto SHA3 0.10.9
(MIT or Apache-2.0) for streaming SHAKE256 and the [hash family](../hash/README.md)
for short inputs. The signing backend and independent verification control is
[`fips205` 0.5.0](https://crates.io/crates/fips205/0.5.0) with only
`slh-dsa-shake-128s` enabled, MIT or Apache-2.0, upstream revision
`9199add82e2b647c908e416c4c7ece2c92112ae2`, crate SHA-256
`4a5a5dcc490a93ad15deabf0534af8b2b6e9d20e01e8066f6fcba4da7e316100`.
No upstream implementation files are copied.

The National Institute of Standards and Technology supplied the ACVP test
data. The 2026-12-13 extraction selected the groups and fields below and
reformatted the JSON. See the [NIST notice](tests/vectors/LICENSE-NIST).

[Verification vectors](tests/vectors/sigver.json) contain the public fields
of all 14 cases in group 25 of the [NIST ACVP sample](https://github.com/usnistgov/ACVP-Server/blob/c719d09ba78c58c8a2083f0967c23fafb2e088bc/gen-val/json-files/SLH-DSA-sigVer-FIPS205/internalProjection.json).
The source SHA-256 is `fc63f0985992bad1e68d24a74b3eec2b82199b4a94b06ba7195b61c44ec092d0`.
Keep tcId, pk, message, context, signature and testPassed in that order.
[Tests](tests/verify.rs) check both paths, the registry control, altered
signature components, incorrect contexts and off-by-one lengths.

Run `cargo test --manifest-path cdk-rsx/Cargo.toml --locked --offline -p cdk-rsx-crypto-slhdsa --features signing`
from the repository root after sourcing `tools/env.sh`. The [signing tests](tests/sign.rs)
compare complete key and signature bytes, then check every signature with
both local verifiers. These public test keys must never be used in applications.
Both projections come from the same NIST ACVP revision as the verification sample.

- [Key generation](tests/vectors/keygen.json) retains all ten cases in
  [group 2](https://github.com/usnistgov/ACVP-Server/blob/c719d09ba78c58c8a2083f0967c23fafb2e088bc/gen-val/json-files/SLH-DSA-keyGen-FIPS205/internalProjection.json),
  source SHA-256 `37e3005b8c9592ea602157e46eb7d9cd17d95455b9c5fc0c1a1a4726609c8592`.
  Keep tcId, skSeed, skPrf, pkSeed, sk and pk.
- [Signature generation](tests/vectors/siggen.json) retains all seven
  deterministic and seven hedged external pure cases in
  [groups 25 and 61](https://github.com/usnistgov/ACVP-Server/blob/c719d09ba78c58c8a2083f0967c23fafb2e088bc/gen-val/json-files/SLH-DSA-sigGen-FIPS205/internalProjection.json),
  source SHA-256 `88ebee9d9aa95a38cd4ecf6c0bb63668782c3af9a931acbcd6364f86e6693347`.
  Keep tcId, sk, pk, message, context, additionalRandomness when present and signature.
