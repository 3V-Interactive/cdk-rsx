# Public-input weighted batch prototype

This `no_std`, allocation-free crate provides BIP340 weighted aggregate
verification and a separate experimental explicit-R ECDSA* control. The
coefficient/API security policy remains under review. Native vector correctness
is not production qualification or evidence of faster IC execution.

```rust
use cdk_rsx_crypto_batch::{Item, Workspace, verify_bip340_batch};
use cdk_rsx_crypto_batch::msm::{self, Algorithm, ProjectivePoint, PublicMsmPoint, Term, Window};

fn verify(items: &[Item<'_>]) -> Result<bool, cdk_rsx_crypto_batch::Error> {
    if items.is_empty() || items.len() > cdk_rsx_crypto_batch::MAX_BATCH {
        return Err(cdk_rsx_crypto_batch::Error::BatchSize);
    }
    let algorithm = Algorithm::Pippenger(Window::new(5).unwrap());
    // The caller owns backing storage. Direct Vec allocation avoids placing
    // a large fixed workspace array on the stack before boxing it.
    let count = 2 * items.len() + 1;
    let mut terms = vec![Term::ZERO; count];
    let mut encodings = vec![[0; msm::ENCODING_BYTES]; algorithm.encodings(count)];
    let mut buckets = vec![ProjectivePoint::IDENTITY;
        if algorithm.uses_jacobian() { 0 } else { algorithm.buckets() }];
    let mut jacobian_buckets = vec![PublicMsmPoint::IDENTITY;
        if algorithm.uses_jacobian() { algorithm.buckets() } else { 0 }];
    let mut workspace = Workspace {
        terms: &mut terms,
        msm: msm::Workspace {
            encodings: &mut encodings, buckets: &mut buckets,
            jacobian_buckets: &mut jacobian_buckets,
        },
    };
    verify_bip340_batch(items, &mut workspace, algorithm)
}
```

Callers must enforce the documented batch bound before allocating based on
untrusted input. Public arithmetic types are re-exported by `msm` solely for
caller-owned buffers. Variable-time branches and bucket addresses reveal scalar
digits: all messages, points and scalars processed here must be public. Signing,
secret scalar multiplication and confidential verification inputs are out of
scope. The library imports no IC API, allocator or ambient randomness.

BIP340 items contain exactly a 32-byte x-only key and 64-byte signature, with the
raw message bytes. Public x and r must be below p and lift to even-Y curve points;
s must be canonical below n, including zero. Messages are bounded to 1 MiB each
and 16 MiB total. There are 1..=500 records. These message limits are local admission
bounds, not BIP340 restrictions. Malformed encodings are errors; a well-formed
incorrect equation returns `Ok(false)`.

The [`schnorr_hints`](src/schnorr_hints.rs) experiment keeps that standard
signature and accepts a canonical even y(P), optionally with canonical even
y(R). Every call checks each supplied coordinate's field range, even parity
and curve equation against the original public or signature x. The direct
checked-field path avoids square-root decompression; an equivalent checked
uncompressed-SEC1 control is available. Hints never change the complete standard
transcript, challenge or weights, and no validated points are saved between calls.
`HintedItem` requires P-Y; nonce Y may be present or absent per row. Cohorts with
no hints use the ordinary `Item` API.

`schnorr_hints::verify_single` uses the established public joint multiplication
without batch coefficients. P-only checks the standard final parity and x;
P+R compares with the checked even nonce point without a final affine inversion.
The hinted batch uses the existing caller-owned workspace and MSM selection.
`Error::PublicY(i)` and `NonceY(i)` reject malformed hints; `Input(error)` retains
the core error. Full fallback rechecks every record and every supplied hint.
`derive_even_y` performs ordinary decompression for client/fixture construction;
its work and the additional 32 or 64 bytes per record belong to the protocol cost.
The hint API is public-input only and has no signing or secret-arithmetic path.

The optional `wasm-msm-simd` feature exposes the separate public
[`simd_msm`](src/simd_msm.rs) experiment. It batches four independent bucket
updates and bucket-sum streams using the existing Wasm SIMD128 field primitive;
standard transcript coefficients and raw/hint validation remain identical.
Caller-owned affine/GLV scratch is rebuilt each call and adds to admission,
preparation and page costs. [Design and scope](SIMD128-EXPERIMENT.md) separate
the native oracle evidence from actual IC qualification.

`verify_bip340_batch` derives weights from a complete ordered, length-framed
transcript using tagged SHA256 and ChaCha20 rejection sampling, with a1=1 and
remaining weights in 1..n-1. The explicit `verify_bip340_batch_randomized` variant
mixes 32 fresh caller-CSPRNG bytes with that transcript after all inputs parse.
The framed seed format and entropy augmentation are documented in the
[research contract](../../research/batch-verification.md). The RNG trait does not
prove entropy quality; a fixed fixture seed is not fresh randomness.

`ecdsa_explicit` accepts SEC1 keys of 33 or 65 bytes, digest 32 and the separate
**compressed R33 || s32** format. It checks valid nonidentity curve points,
`r=x(R) mod n !=0`, nonzero canonical s, and an explicit low-S policy. It preserves
valid x(R)>=n cases. Its independent full-field coefficients aggregate
`sR-rQ-zG=identity`, without S inversion. Both transcript-deterministic and fresh
caller-entropy APIs exist. This format is **not standard compact r||s, recoverable
ECDSA, ECDSA_rec, or HSS-rand**. Converting a compact signature with the existing
secp producer performs individual verification and must be counted separately.

Both families' `*_with_fallback` functions return a `BatchReport` and fill a
caller-supplied verdict slice. An accepted aggregate marks every row true with
its normal probabilistic soundness. On aggregate failure or malformed records,
all N records receive exact individual checks using the selected MSM backend;
there is no random sampling or early exit. Worst case is one aggregate plus N
single checks. Workspace, message/count and randomness errors propagate; ignore
output after `Err`. Public scratch may contain intermediate values after failure;
the next call validates and overwrites all used slots. No batch state is cached
or persisted, and callers must keep the exact input bytes fixed through the call.

MSM retains validated affine inputs for mixed bucket additions and tracks public
bucket occupancy to skip each first addition and empty bucket accumulations.
It supports unsigned and signed Pippenger windows 2..8 and a binary Straus control.
Signed windows retain the final carry and use half as many buckets. The GLV
candidate reuses k256's established split into signed 128-bit components and
derives public endomorphism images during the call. It uses two encoding slots
per term and no saved key tables. Callers use `algorithm.encodings(count)` and
`algorithm.buckets()` for that backend's scratch counts. At N=100/unsigned window 5,
native backing is 38,433 bytes; signed window 6 needs 38,577 bytes. Verdict storage
adds 100 bytes. GLV window 7 needs 49,818 bytes at N=100. At N=500/unsigned window 8,
combined backing is 206,389 bytes; GLV window 8 needs 221,134 bytes including verdicts.
The separate signed Jacobian candidates use opaque public accumulators and
explicit identity/equal/opposite branches. Their final batch equation checks
identity directly, without affine conversion. Jacobian GLV window 7 needs 50,330
bytes at N=100; window 8 needs 222,158 bytes at N=500 including verdicts. These
are native debug-field layouts; actual Wasm pages are measured separately.
Fixed stack frames are extra and remain unmeasured. Benchmark adapters allocate each backing Vec directly in
setup. Fresh cryptographic parsing remains in the body; a common per-run
borrowed-descriptor Vec is explicitly included in both aggregate and root
individual controls. The library itself performs no allocation.

[Tests](src/tests.rs) cover all 19 official BIP vectors, arbitrary MSM controls
at every window 2..8, full-width signed carries, long Jacobian chains,
strict boundaries, coefficient sampling and cancellation. [ECDSA tests](src/ecdsa_tests.rs)
check all 306 independent producer verdicts, both S policies and all four x>=n
cases. Mixed cohorts and complete fallback are checked at 1/8/32/100/128/500.
[Provenance](PROVENANCE.json) records source/vector/dependency hashes and the
native integration test evidence; [licensing](LICENSING.md) records reuse terms.
[Research notes](../../research/batch-verification.md) preserve the 2012/2026 paper
access limits and the narrowly scoped 2025 precursor cancellation reproducer.

The native diagnostic `cargo test --manifest-path crypto/Cargo.toml -p
cdk-rsx-crypto-bench-cases --offline --locked native_fresh_distinct_primary100_sweep
-- --ignored --nocapture` includes fresh parsing and coefficient generation in
each run over 100 distinct signers. It reports host timing only; IC instructions,
page charges and whole-message qualification require the canonical Wasm runner.
