# Round four paper kernels

Base: `ea1bf9f5bda30291fdb4205fcf514637144c9351`. Isolated tree:
`playground/minima-r4-20261022/worktrees/papers`. No shared hash, engine,
SDK, Store, retained layout, fixture or wire changes. All preparation remains
inside the same public operation. IC selection belongs to the parent run.

## Ranked candidates

1. **Memento / Aeris fixed-width decode.** Current Main Aeris scalar profile
   attributes 31,602 static instructions / 137 entries to `ReadSpan::value`,
   versus 272 / 2 to `Collection::read_at`. Aligned eight-byte metadata lanes
   now load directly. In-window one-to-eight-byte slot values use exact LE
   scalar assembly, avoiding a zero-filled eight-byte temporary and variable
   copy. Node-crossing values retain the original staging path. Bounds,
   window sizes, metadata rank/select order, payload validation, corruption
   checks and storage reads are retained. This reaches point and range loops
   in both families, including the 32-request cases (2.125M / 2.106M complete
   mean instructions before this round).
2. **QSketch batch guard.** Duplicate-32 currently averages 3.819M complete
   instructions with 720k heap-page charges. Hoist the exact normal power of
   two for a register's guard out of its key loop; recompute only when that
   register increases. Also hoist the saturated-register check, with the same
   exit after a saturating update. Weight multiplication operand order,
   uniforms, hash lanes, rank/log expressions and original per-register key
   order are unchanged. Existing mixed/extreme immutable-weight batch tests
   check every intermediate increase and final register byte.
3. **Omni conjunction intersection.** Scalar profile attributes 8,200 static
   instructions / 328 entries to `sample`, out of 36,050 static instructions.
   Retain the current right-hand sample while advancing candidates; each
   right-hand sample is decoded at most once. Candidate order and writes are
   unchanged. Every selected cell is still read for its header and contributes
   to maximum count even after the intersection becomes empty. No new sample
   scratch, reordered floating sums or short-circuited validation.
4. **SetSketch batch cutoff cache — separately selectable.** Duplicate-32
   currently averages 3.194M complete instructions. Replace the single weak
   initial-page-minimum guard with a conservative initial-register guard,
   quantized downward to share expensive cutoff math. A call-local 64-entry
   direct cache holds only bucket identities and cutoff values (~648 native
   bytes); it is neither a key cache nor retained state. Width is
   `clamp(floor(0.125/ln(base)),1,128)`. For initial rank `r`, rounded rank
   `q=floor(r/width)*width <= r <= every later rank`, so the existing safe
   cutoff for `q` excludes no increase. Full bucket identity is checked on
   every lookup. `u16::MAX` is an unused sentinel: unsaturated ranks satisfy
   `r<Q<=65535`, and bucket<=r. Product bucket*width<=r cannot overflow.
   Hashes, possible-increase rank math and intermediate increase counts stay
   exact. Extra stack/page costs and cache misses require actual IC selection.

The Set source-level count model is `set-cutoff-model.py/json`. It reproduces
the configured 2048 canonical keys and all 32 saved duplicate-32 starts using
the exact wrapping XXH64 lanes, then host logarithms for the unchanged rank
expression. It is a math-call model, not an IC measurement or floating-point
qualification. Over those calls, rank evaluations fall **3563→499**, while
cutoff exponentials rise **32→1760**. A 16-entry prototype would need 17,152
cutoff exponentials and was rejected before native/IC selection. The model
predicts fewer transcendental calls for the 64-entry choice, not a guaranteed
instruction gain.

## All thirteen families and deferred routes

| Family | This round / reason to leave other paths unchanged |
| --- | --- |
| Ribbon | Unchanged. Prepared hash and at most two bounded row spans already present; byte XOR unrolling has no profile-backed benefit. Preserve arbitrary assigned V-byte values. |
| Rateless IBLT | Unchanged. SCAN/VERIFY grouping could reduce fixed-record reads, but must retain each exact work unit, partial-progress cursor and early singleton/duplicate transition. This needs a separate bulk scan design, rather than an unproven fast path in this batch. |
| Memento | Direct metadata/slot decoding above; no keepsake encoding, multiplicity or authoritative-set change. |
| SetSketch | Separately selectable guard cache above. No estimator sum regrouping or alternate algorithm. Estimator memoization may have low rank reuse with base1.001; deferred without measured evidence. |
| Breadcrumb | Unchanged. Primary/overflow probes already bounded, positive semantics and exact-transition deletion precondition retained. |
| QSketch | Exact batch guard hoist above. Solver/estimate, immutable weights and byte encoding unchanged. |
| OmniSketch | Exact conjunction loop above. No S1 sample changes, discarded cell counts or new retained query cache. |
| DDSketch | Unchanged. Rational quantile-many scan already groups ranks. Streaming merge / grouped writes need separate late-fault and mutation-preflight proof; low scalar query residual does not justify incidental changes here. |
| ExaLogLog | Unchanged. Prior round exact integer coefficient grouping already present; no alternate estimator, tolerance or bisection path. |
| ZOR | Unchanged. Five positions already grouped by source node; auxiliary sorted lookup remains mandatory. |
| Aeris | Shared direct decoding above; adaptive fingerprint, extension and padding checks retained. |
| GraphCutset | Unchanged. Prior generic prefix batch already computes each vertex XOR once and preserves request output order; no skipped cut selection. |
| PHOBIC | Unchanged. Prepared hash and <=5-byte pilot decode already present; no changed pilot probability, seeds or overflow placement. |

## Qualification

Source freeze: `native-source-freeze.json` records exactly six changed files.
The single native batch is `native-checks.sh`, using the shared whole-command
lease, pinned environment, content freshness, locked offline dependencies and
at most eight jobs. It runs the complete Minima crate and normal/IO paper
fixtures. `native-checks.log` and dependency metadata are retained alongside
this note. New tests cover all value widths at node/window boundaries and
quantized-cutoff cache collisions across minimum/maximum bases. Existing exact
rank, scalar/batch, immutable/extreme-weight, per-cell intersection, storage
traffic, corruption and fault tests remain active.

Native status: **PASS**, exit0; 267 unit +40 integration +12 doctests, one existing ignored test; 5 normal +5 IO paper fixture tests. The shared lease is released and no owned native process remains. No Wasm build, IC run or claimed IC win in this tree.
The before instruction figures are round-three actual Main means from
`minima-next-20261022/results/main/papers-run/result.json`; the 720k charge is
common heap-page access cost. Its complement is a non-heap-page remainder,
not a claim of pure computation. These scalar profiles do not attribute the
unprofiled duplicate-32 batch bodies.

Scoped commits: `7242118d` metadata/slot decode +edge tests; `268f6702` Omni intersection; `65cbcba8` Q batch guard; `923e376b` separately selectable Set cutoff cache +bound tests. `native-receipt.json` pins full IDs, the unchanged six-file source freeze, dependency metadata and successful log. Parent combined candidate `fea7cd12` owns actual IC qualification; all four remain provisional until those measurements.
