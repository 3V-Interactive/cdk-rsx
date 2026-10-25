# Numeric sketch optimization notes — 21 October 2026

Frozen candidates are `307d9a31` and `5277bb72`, based on `9ede538d`.
They change `hash.rs`, SetSketch, QSketch, ExaLogLog and focused tests.
They introduce no retained register/key cache, alternate sketch mechanism,
persisted layout, compatibility reader or migration. Complete IC performance
and numeric-equivalence qualification remain with the root's rebuilt artifacts.

## Techniques and soundness

- **Exact prepared hash:** `Xxh64Pair` prepares XXH64's first stage for the
  invariant first LE u64 lane. The length stays sixteen bytes; the second lane
  is still the register index, with the original domain seed, rounds and
  avalanche. The result equals general XXH64 of both lanes, not a hash of a
  prefix hash. This transient scalar replaces repeated input assembly and the
  repeated first lane. The existing source-bound `XXH64_POLICY` still pins the
  implementation; unchanged bytes do not imply unchanged compiled cost.
- **SetSketch rejection:** for page minimum rank r, reject a sampled u only
  when `u > 20*b^(-(r-1))`, with saturating subtraction at zero. Since
  `-ln(1-u) >= u`, this puts the candidate below the current page minimum.
  A full rank of slack protects floating-point comparison. Cutoff 20 at r=0/1
  rejects nothing. Saturated registers need no new candidate. Every possible
  increase keeps the original ln_1p, ln, floor and clamp. Each valid old rank
  is still checked; no duplicate identity set is remembered.
- **QSketch rejection:** encoded old rank e can increase only if
  `-ln(u) <= weight*2^(126-e)`. Reject when
  `1-u > weight*2^(127-e)`, using `-ln(u) >= 1-u` and a factor-two margin.
  Scaling uses an exact normal power of two; extreme underflow cannot hide a
  possible increase, and overflow disables rejection. Weight validation still
  precedes mutation. The immutable weight logarithm is evaluated once per
  observation. Possible increases use the original logarithms and rounding.
  Byte 254 is already saturated. The 52-bit midpoint range is exactly
  `[2^-53, 1-2^-53]`; an actual sampled u never equals zero or one.
- **SetSketch joint scan:** collect each sketch's corrected-cardinality sums,
  zero/saturated counts and register comparisons in the same page pass. Each
  sum retains its original register order. Empty peers supply logical zeros
  without writing a zero image into their workspace. Two distinct borrowed
  workspaces remain required; no loan crosses an asynchronous boundary.
- **QSketch/ExaLogLog likelihood work:** find the first/last occupied bins once,
  preserve their ascending addition order, and obtain consecutive thresholds
  by multiplication by 0.5. Every used power remains normal and exact. Bisection
  retains its original bounded log bracket and likelihood, but stops when the
  rounded midpoint equals an endpoint: remaining old iterations would return
  the same rounded midpoint. No extra histogram/table/cache is added.

These changes preserve independent exponential-register SetSketch, immutable
weighted-distinct QSketch, and dense t=2/d=24 ExaLogLog with their existing
estimators, merge rules, finite ranges and statistical interpretation. They
do not implement ordered exponential updates, QSketch-Dyn, sparse ExaLogLog,
or a new estimator. O(M) hashing/scanning remains. Native traffic and fewer
logarithms do not prove lower complete IC instructions or page fees.

## Verification and reference pins

`threshold-hash-native.log` records 223 library passes and one existing ignored
screen. `single-pass-native.log` records 43 focused sketch passes and 7 Exa
passes. Gates used the pinned environment, locked offline dependencies,
jobs<=8 and the exclusively leased shared native target. Existing tests cover
independent register definitions, merge/duplicate laws, immutable-weight
rejection, direct likelihoods, seeded ensembles, empty/censored/corrupt states
and ownership. Added tests compare prepared/general hashes and official XXH64
vectors; compare every multi-page state against an unskipped calculation;
check rank/weight boundaries; and assert one joint read per payload page,
unchanged standalone estimate bits and untouched empty-side workspace.

`float-bound-audit.json` records 5,409,651 Set and 14,752,536 Q candidate checks,
including every supported Set base and 4096 random finite weights plus numeric
extremes, and 800 selected 90-digit Decimal checks. No skipped increase was
found. `audit-float-bounds.py` reproduces this independent supporting audit;
it is not a Wasm equivalence or accuracy experiment. Independent read-only
hash/float/solver/lifetime proof review passed.

Existing provenance remains authoritative: SetSketch paper 2101.00314v3 and
reference `0341b8217388ba048dfcbcc0fa5799c19ad6c3bd`; QSketch 2406.19143v1 and
reference `69a91a75be506c026b82a321c2f78370f22af1db`; ExaLogLog 2402.13726v2 and
reference `d55cc001d4ba521e06411cd7140475b82ee29949`. General XXH64 vectors came
from the official v0.8.3 C reference. Reference implementations were reviewed
for the original independent implementations; no restricted reference source
was copied or translated. The existing paper evidence packet owns their
notices, original oracles and historical qualification.

## Deferred prototype

`deferred-batch-and-score.patch` is saved, untested, unmerged and unapplied.
It sketches narrow Exa scalar scratch, borrowed bounded page-grouped Exa
batches, one-block admission guards and derivative-score Set joint solving.
The root froze the two tested commits before IC measurements. None of those
prototype APIs or alternate solver loops belongs to the measured candidate.
