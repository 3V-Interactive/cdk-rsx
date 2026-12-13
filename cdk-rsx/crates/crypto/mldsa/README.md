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

### Verify two fresh keys

Use `Workspace::verify_pair_bytes(keys, messages, contexts, signatures)`
for two independently signed messages. The four arguments each contain
two borrows in the same order. Keys are exact 1,312-byte arrays. Messages,
contexts and signatures are byte slices. The result is a separate Boolean
for each input, even when the other input is malformed. Pairing overwrites
the current preparation. Call `prepare_paired_bytes` before the next
single-key `verify`.

With the SIMD option below, the [paired verifier](src/verify/pair.rs)
expands one matrix row per key. The two SHAKE128 lanes use different key
seeds at the same row and column. Each short prefix replays its own entry.
Paired SHAKE256 computes the two key digests, the first challenge sampling
blocks and the final transcript hashes. If a challenge needs another block,
that lane replays its own commitment through the streaming sampler. Message
representatives use paired hashing when the two context lengths match and
the two message lengths match. Otherwise each lane hashes its own frame
separately. Each signature has its own equation and comparison.

A decoding error rejects that lane and checks its sibling through the
single-key path. Other builds use the single-key path twice. Both modes
reuse one workspace. For repeated keys, prepare once per group. Use the same
single-key path for an odd tail.

### Optional SIMD128 transforms

The `simd128-ntt` feature selects [four-lane transforms](src/verify/simd128.rs)
only on wasm32 or wasm64 built with `-Ctarget-feature=+simd128`. All other
builds use the [scalar verifier kernels](src/verify/scalar.rs). This option
also selects [packed decoding, sampling and hint encoding](src/verify/simd128/packed.rs)
for public data. It affects streaming verification, both preparation methods
and prepared verification. Key generation, signing, upstream verification
and workspace sizes stay unchanged.

The SIMD transforms interpret each 32-bit lane as signed. They use
bit-reversed powers of 1753 centered modulo q = 8,380,417. For each
centered root w, precompute s = floor(wR/q), where R = 2³². The signed
high word of xs gives h = floor(xs/R). The Shoup error is
`xw/q − h = frac(xs/R) + (x/R) frac(wR/q)`. Since |x| < R/2, the product
t = xw − hq lies strictly between −q/2 and 3q/2. Its low 32 bits give
the exact signed result, including when either multiplication wraps.

- Forward butterflies compute a + t and a − t. Starting with magnitude
  below q, eight stages give magnitude below 13q. To canonicalize, first
  add 13q. For 0 ≤ y < 26q, subtracting floor(y/2²³)q leaves less than
  2²³ + 25(2²³ − q) < 2q. One conditional subtraction suffices.
- For an inverse stage with half-width m, the inputs have magnitude below
  mq. Both a + b and b − a have magnitude below 2mq ≤ 256q < R/2. The
  difference uses the roots in reverse order, with the reversed subtraction
  supplying the sign. Multiplying both final branches by R/256 modulo q
  cancels the pointwise Montgomery factor and the transform length.
  The difference branch folds this scale into its root. Each output needs
  at most one addition or subtraction of q to become canonical.

The four longest stages work on sixteen vectors at a time, first across
four groups of four and then within each group. The four shortest stages
use four adjacent vectors, shuffling pairs for the last two stages.
The inverse transform reverses this schedule.

Each paired matrix stream decodes the first 256 candidates in groups of
64. If any candidate reaches q, a bit mask identifies the rejected positions
and the sampler slides the accepted runs together in order. The remaining
24 triples can fill the gap before replay. Matrix entries and the transformed
public polynomials in a prepared key use canonical residues.

The byte workspace keeps the four transformed responses and the challenge
at magnitude below 13q until the row product. With a prepared key the
five-term sum has magnitude below 65q². A fresh pair also defers reducing
the transformed public polynomial, so the bound becomes
(4 × 13 + 13²)q² = 221q² < Rq/2. Both sums fit signed 64-bit lanes. The
signed Montgomery multiplier has magnitude at most R/2, so adding its
product with q cancels the low word and leaves a signed high word of
magnitude below q. The inverse accepts that word directly. Single-key
streaming verification retains its one-entry accumulator.

The [SIMD tests](src/verify/simd128/tests.rs) compare each transform
independently with scalar outputs on every basis vector, boundary values
and seeded inputs. They also check signed row equations, rejection order,
strict response bounds in every field and high-bit packing over all residues.

## Sources and tests

The production backend is unmodified [IntegrityChain fips204 0.5.0](https://github.com/integritychain/fips204/tree/66129c49273f3daa1338f9634acdf84ee8d1faf8)
with only `ml-dsa-44` enabled. The local verifier implements Algorithms
3 and 8 with RustCrypto `sha3` 0.10.9 and the SDK hash crate. The latter
supplies paired matrix expansion. Under the SIMD option it also supplies
SHAKE256 for challenge sampling, the final challenge digest and paired
message representatives. An independently hashed representative uses the
SDK implementation when its framed input fits one padded rate block.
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
