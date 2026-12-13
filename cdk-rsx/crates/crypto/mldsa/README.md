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

### Borrow initialized bytes for a batch

`with_workspace` uses the first `WORKSPACE_BYTES` (28,736) bytes of an
exclusive slice. Its starting address must satisfy `WORKSPACE_ALIGN` (8 on
wasm32 and wasm64). A short or misaligned slice returns `None` before any
write. Larger buffers keep their unused suffix. The initial bytes can have
any values. The caller owns cleanup once the synchronous borrow ends.

```rust
use cdk_rsx_crypto_mldsa::{PUBLIC_KEY_BYTES, with_workspace};

fn check_group(
    bytes: &mut [u8],
    public: &[u8; PUBLIC_KEY_BYTES],
    records: &[(&[u8], &[u8])],
    results: &mut [bool],
) -> Option<()> {
    assert_eq!(records.len(), results.len());
    with_workspace(bytes, |work| {
        work.prepare_paired_bytes(public);
        for (&(message, signature), verdict) in records.iter().zip(results) {
            *verdict = work.verify(message, b"", signature);
        }
    })
}
```

For several keys, loop over groups inside the closure. Each preparation
replaces the full matrix, transformed public polynomials and key digest in
place. `prepare_paired_bytes` borrows the exact encoding. `prepare_paired`
accepts an existing `&PublicKey`. Both reuse the row accumulator for the two
SHAKE streams during expansion. Each new scope rejects verification until
the first preparation completes. Every subsequent call checks the complete
signature independently, even after rejection or a key change.

### Optional SIMD128 transforms

The `simd128-ntt` feature selects [four-lane transforms](src/verify/simd128.rs)
only on wasm32 or wasm64 built with `-Ctarget-feature=+simd128`. All other
builds use the [scalar verifier kernels](src/verify/scalar.rs). This option
also selects [packed decoding, sampling and hint encoding](src/verify/simd128/packed.rs)
for public data. It affects streaming verification, both preparation methods
and prepared verification. Key generation, signing, upstream verification
and workspace sizes stay unchanged.

The regular transforms take and return canonical residues modulo q = 8,380,417.
The SIMD implementation uses ordinary bit-reversed powers of 1753. For each
root w it precomputes the Shoup quotient s = floor(wR/q), with R = 2³².
Widening products give h = floor(xs/R). For 0 ≤ x < R, the two roundings
give 0 ≤ xw/q − h < 1 + x/R < 2. Thus xw − hq lies in [0, 2q), and its
low 32 bits give the exact result even when the products wrap.

- Forward butterflies output a + t and a + 2q − t for a reduced product
  t < 2q. Eight stages give x < 17q. Subtracting floor(x/2²³)q leaves
  less than 2²³ + 16(2²³ − q) < 2q. One conditional subtraction suffices.
- An inverse stage with half-width m starts with a, b < mq. Both a + b
  and b + mq − a are below 2mq. The latter uses the roots in reverse
  order, with the reversed difference supplying the sign. Multiplication
  reduces it below 2q. The final bound is 256q < R. Scaling by R/256
  modulo q cancels the pointwise Montgomery factor and the transform
  length, followed by one conditional subtraction.

The six longer stages run in pairs over four vectors. The last inverse
butterfly folds the scale into the root on its difference branch. The two
shortest stages shuffle adjacent groups of eight coefficients.

Paired preparation checks 16 consecutive 23-bit candidates at once.
Any group with a rejection goes through the ordered scalar sampler.
Prepared verification accumulates each row in two pairs of unsigned
64-bit lanes. With canonical inputs, adding q² before subtracting the
challenge term and adding the four matrix terms keeps each sum in
[0, 5q²). One Montgomery reduction suffices since 5q² < Rq.
Streaming verification retains its one-entry accumulator.

The byte workspace keeps the forward transforms of the four response
polynomials and challenge below 17q until the row product. The matrix and
transformed public key still use canonical residues. Adding 17q² before the
subtraction keeps the five-term sum in [0, 85q²). Since 85q² < Rq, one
Montgomery reduction returns the same canonical residue. The scalar path
and other SIMD verification methods keep the original bounds.

The [SIMD tests](src/verify/simd128/tests.rs) compare each transform
independently with scalar outputs on every basis vector, boundary values
and seeded inputs. They also check signed row equations, rejection order,
strict response bounds in every field and high-bit packing over all residues.

## Sources and tests

The production backend is unmodified [IntegrityChain fips204 0.5.0](https://github.com/integritychain/fips204/tree/66129c49273f3daa1338f9634acdf84ee8d1faf8)
with only `ml-dsa-44` enabled. The local verifier implements Algorithms
3 and 8 with RustCrypto `sha3` 0.10.9 and the SDK hash crate. The latter
supplies paired matrix expansion. Under the SIMD option it also supplies
SHAKE256 for challenge sampling, the final challenge digest and message
representatives whose entire framed input fits one padded rate block.
The independent test
implementation is [RustCrypto ml-dsa 0.1.3](https://github.com/RustCrypto/signatures/tree/358f4a76d033b9e440d1e2caf3f916af009b4ea1/ml-dsa).
Both ML-DSA packages include MIT and Apache-2.0 licenses.
[Provenance](PROVENANCE.json) records archive hashes and test selection.

The [vectors](tests/vectors/) are from the National Institute of Standards
and Technology. The 2026-12-13 extraction preserves three complete case
objects and reindents the JSON. See the [NIST notice](tests/vectors/LICENSE-NIST).
The [tests](src/tests.rs) compare complete key and signature bytes, verify
in both directions with RustCrypto, and exercise malformed encodings and
workspace recovery.
