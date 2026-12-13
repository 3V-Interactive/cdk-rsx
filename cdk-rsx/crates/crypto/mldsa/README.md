# ML-DSA-44

Pure [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) key generation,
signing and verification. This `no_std` package uses fixed storage and takes
all entropy from its caller. It has no IC, persistence, heap or OS RNG
dependency. The API accepts raw message bytes and contexts of 0–255 bytes.
It does not expose HashML-DSA or a caller-computed message representative.

| Input or output | Bytes |
| --- | ---: |
| Secret seed ξ | 32 |
| Signing randomness rnd | 32 |
| Encoded public key | 1,312 |
| Expanded signing key export | 2,560 |
| Signature | 2,420 |

```rust
use cdk_rsx_crypto_mldsa::{Error, PublicKey, SigningKey, keygen_from_seed};

fn roundtrip(seed: &[u8; 32], rnd: &[u8; 32], message: &[u8]) -> Result<(), Error> {
    let pair = keygen_from_seed(seed);
    let pk = PublicKey::from_bytes(pair.public.as_bytes())?;
    let sk = SigningKey::from_seed(seed, &pk)?;
    let signature = sk.sign(message, b"example-v1", rnd)?;
    assert!(pk.verify(message, b"example-v1", &signature));
    Ok(())
}
```

Generate ξ uniformly with a cryptographically secure generator and protect
it as a signing key. Import recomputes the key pair from the compact seed
and checks its public half against the expected key. Arbitrary expanded keys
are not accepted. The upstream decoder checks coefficient ranges but does
not establish consistency of every derived field. The ACVP tests alone
use that decoder on published fixtures. Every 1,312-byte public encoding
is defined by pkDecode. Authenticate the public key separately.

Supply fresh, independent uniform rnd for each hedged signature.
`sign_deterministic` uses zero rnd. The backend caps rejection sampling at
814 attempts and reports failure. Its source-level constant-time claim
applies within attempts. The number of attempts varies. The backend wipes
secret keys and sensitive intermediates on drop and `to_expanded_bytes`
returns a zeroizing buffer. The caller owns its seed, randomness and
copies. Compiler spills, moves, earlier stack copies and interrupted
executions can leave residual material. No compiled side-channel audit or
FIPS validation is claimed.

## Verification choices

- `PublicKey::verify` uses the pinned upstream implementation on every call.
- `PublicKey::verify_streaming` expands one 1,024-byte matrix entry at a time.
- `PublicKey::prepare` builds a 20,544-byte `PreparedPublicKey` for repeated
  use. It holds the public matrix, transformed public polynomials and key
  digest. Its `verify` method still checks each independent signature.
- `PublicKey::prepare_paired` builds the same key with the
  [hash crate's paired SHAKE128](../hash/README.md#keccak-and-shake).
  It expands adjacent columns into two reusable 840-byte buffers. If a
  lane yields fewer than 256 coefficients, scalar expansion recomputes
  that entry from the beginning. Wasm with SIMD128 uses paired vector
  lanes. Native tests use two scalar lanes.
- `verify_streaming_with_scratch` and `PreparedPublicKey::verify_with_scratch`
  borrow one 8,192-byte `VerificationScratch`, reusable after success or
  rejection. The convenience methods allocate this workspace on the stack.
  The sizes exclude compiler frames, hash state and other temporaries.

The two local verifier paths are experimental and only process public data.
They check exact signature length, canonical hints, the strict response
norm and the recomputed challenge. Their shared arithmetic has separate
schoolbook and rounding tests. Keep upstream verification as a control
pending independent review and matched installed measurements.

## Sources and tests

The production backend is unmodified [IntegrityChain fips204 0.5.0](https://github.com/integritychain/fips204/tree/66129c49273f3daa1338f9634acdf84ee8d1faf8)
with only `ml-dsa-44` enabled. The local verifier implements Algorithms
3 and 8 with RustCrypto `sha3` 0.10.9 for all SHAKE operations except the
optional paired matrix expansion. The independent test
implementation is [RustCrypto ml-dsa 0.1.3](https://github.com/RustCrypto/signatures/tree/358f4a76d033b9e440d1e2caf3f916af009b4ea1/ml-dsa).
Both ML-DSA packages include MIT and Apache-2.0 licenses.
[Provenance](PROVENANCE.json) records archive hashes and test selection.

The [vectors](tests/vectors/) are from the National Institute of Standards
and Technology. The 2026-12-13 extraction preserves three complete case
objects and reindents the JSON. See the [NIST notice](tests/vectors/LICENSE-NIST).
The [tests](src/tests.rs) compare complete key and signature bytes, verify
in both directions with RustCrypto, and exercise malformed encodings and
workspace recovery.
