# Public-input weighted batch prototype

This `no_std`, allocation-free crate provides BIP340 weighted aggregate
verification and a separate experimental explicit-R ECDSA* control. The
coefficient/API security policy remains under review. Native vector correctness
is not production qualification or evidence of faster IC execution.

```rust
use cdk_rsx_crypto_batch::{Item, Workspace, verify_bip340_batch};
use cdk_rsx_crypto_batch::msm::{self, Algorithm, ProjectivePoint, Term, Window};

fn verify(items: &[Item<'_>]) -> Result<bool, cdk_rsx_crypto_batch::Error> {
    if items.is_empty() || items.len() > cdk_rsx_crypto_batch::MAX_BATCH {
        return Err(cdk_rsx_crypto_batch::Error::BatchSize);
    }
    let algorithm = Algorithm::Pippenger(Window::new(5).unwrap());
    // The caller owns backing storage. Direct Vec allocation avoids placing
    // a large fixed workspace array on the stack before boxing it.
    let count = 2 * items.len() + 1;
    let mut terms = vec![Term::ZERO; count];
    let mut encodings = vec![[0; 32]; count];
    let mut buckets = vec![ProjectivePoint::IDENTITY; 31];
    let mut workspace = Workspace {
        terms: &mut terms,
        msm: msm::Workspace { encodings: &mut encodings, buckets: &mut buckets },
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

MSM supports unsigned Pippenger windows 2..8 and a simple binary Straus control.
At N=100/window 5, native backing is 46,272 bytes; verdict storage adds 100 bytes.
At N=500/window 8, combined backing is 245,428 bytes. Fixed stack frames are extra
and remain unmeasured. Benchmark adapters allocate each backing Vec directly in
setup. Fresh cryptographic parsing remains in the body; a common per-run
borrowed-descriptor Vec is explicitly included in both aggregate and root
individual controls. The library itself performs no allocation.

[Tests](src/tests.rs) cover all 19 official BIP vectors, arbitrary MSM controls,
strict boundaries, coefficient sampling and cancellation. [ECDSA tests](src/ecdsa_tests.rs)
check all 306 independent producer verdicts, both S policies and all four x>=n
cases. Mixed cohorts and complete fallback are checked at 1/8/32/100/128/500.
[Provenance](PROVENANCE.json) records source/vector/dependency hashes and the
native integration test evidence; [licensing](LICENSING.md) records reuse terms.
[Research notes](../../research/batch-verification.md) preserve the 2012/2026 paper
access limits and the narrowly scoped 2025 precursor cancellation reproducer.
