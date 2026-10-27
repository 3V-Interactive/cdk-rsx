# R4 radix protocol source review

Base: `bcac71eaf0a8e82dffa3b1db8c4c2882e9fa02a8`.
Owned implementation: `crypto/algo/batch/src/radix_certificate.rs` and children.
No manifests, locks, SDK, canister, SIMD MSM or vendor field files changed.

Commits:

- `6e6151b52507a9b339a4894cc3d51184a71dc618`: deferred bounded coefficient carries.
- `11a63856477547259f610b8ed62abca898d927f4`: in-call checkpoint preparation reuse and four-row challenge hook.

The second commit requires the helper lane's
`4f7952f7c3f67b6d640c4a6d487df5ae2ae79bff` (`challenge_scalars4` and
`store_prepared_item_with_challenge`). Apply that helper before compiling the
combined source. Root owns all compilation and installed-Wasm measurements.

## Exact integer bound

For b-bit scalar digits, let m=ceil(256/b), h=256-b*(m-1), and
D=sum(d_j). The maximum D is `(m-1)*(2^b-1)+(2^h-1)`.
For every supported b8..28, D<2^32. A simple loose bound already proves this
for b<=27 because m<=32; b28 has m=10 and 10*2^28<2^32.
The bound is false at b29, so b29..32 retain per-digit carry propagation.

For challenge limb r_j,i<2^32, a lazy product diagonal is
`P_i=sum(d_j*r_j,i)<=D*(2^32-1)`. With an incoming carry <=D-1 for D>0,
`P_i+carry<=D*2^32-1<2^64`; for D=0 all intermediates are zero.
The final carry is <2^32. t128 uses four live radix32 challenge limbs;
t160 uses five. The original coefficient-bit check and canonical Scalar
conversion remain after accumulation, with no modular reduction or truncation.
Neither challenges nor weighted original scalars change.

## Checkpoint behavior and ownership

The grouped producer's existing fresh input validation, weights, original
digits and column construction moved into a shared private function. Both
ordinary and combined entry points use it. `checkpoints::prove_grouped`
normalizes and encodes the exact same columns, then retains their generated
affines in existing `workspace.checks` scratch for suffix production. It never
accepts an external prepared point or a query verdict. Standalone `extend`
still decodes and validates every supplied column. Verifiers retain every
canonical point check, exact checkpoint recurrence, terminal identity and
randomized relation.

The dependent Horner producer stays in `PublicSimdPoint4` across doublings;
only its live lane is scattered when saving a checkpoint. This removes
repeated pack/extract transitions; it still runs the same four-lane field
arithmetic with three identity lanes. Existing scalar PublicMsmPoint exposes
no batch affine normalization; converting each saved scalar point separately
would add inversions, so that alternative was not implemented.

Verification converts each decoded saved checkpoint to PublicSimdAffine once
in existing MSM affine scratch, then reuses it for its two recurrences. At most
m-2 slots are used; admitted scratch has at least 2*N+1+m slots. The relation
overwrites this scratch after reconstruction. No point, key, query verdict or
table survives the call, and workspace bounds do not increase.

Radix input preparation uses the helper lane's exact four-message challenge
routine for full four-row chunks after the existing full shape validation.
Every P/R hint and canonical s check still runs. The final 1..3 rows retain the
existing scalar store. The complete ordered transcript and full-field weights
are unchanged. Independent query filtering remains outside this lane.

## Validation scope

`protocol-source-oracles.py` is a reproducible stdlib-only Python source/math
oracle. `protocol-source-oracles.json` records PASS for 5,000 coefficient
cases, 300 independent binary byte-carry cases, ten hashlib/BigInt coefficient
vectors and six independently encoded affine-secp256k1 checkpoint vectors.
Rust fixtures include those fixed vectors, ordinary/combined complete proof
equality for every b8..32 and t128/t160, repeated public keys, a malformed
duplicate hint, and N1 verification with the original minimum scratch.
`rustfmt` and `git diff --check` passed. No Cargo, native compilation, Wasm build
or PocketIC run was performed in this lane. There is no measured performance
claim in these source results.

The implementation uses existing checked point/field kernels and exact integer
identities. No new protocol, security assumption or primary paper is introduced.
The experimental Fiat-Shamir/outer-batch audit boundary in
`crypto/research/query-batch-hints.md` remains unchanged. Both challenge widths,
all proof bytes, all transcript frames and independent checks remain required.

## Root canister wiring

For extended+fast query production only, call
`radix_certificate::checkpoints::prove_grouped(items, params, &mut complete_proof, workspace, window)`
before splitting its buffer. This replaces that branch's ordinary grouped
producer followed by checked `extend`. Packed and record-object routes have
the same substitution. Nonextended and nonfast production keep their existing
entry points. Update entry points and proof formats require no change.

## Deferred candidates

Prepared domain-tag hashing affects only a few compressions per call; the SHA
helper lane targets the repeated BIP340 challenges instead. Four-wide proof
point validation needs a narrow checked affine constructor in the vendor API;
no safe existing constructor materializes validated AffinePoints after an
independent SIMD field check, so no duplicate check or unchecked constructor was
added. No source or performance claim is made for these deferred candidates.
