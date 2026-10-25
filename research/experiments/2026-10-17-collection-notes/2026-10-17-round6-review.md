# Independent review: round six

Baseline: `0ad1dd5d2ebc913f440fab974686982b75f28477` and the accepted
[045958 comparison](../../archive/benchmarks/reports/bench-2026-10-17-045958-comparison.md). Production is
read-only for reviewers; the measurement owner controls canonical changes,
builds and execution. Source approval permitted measurement without predetermining acceptance.

**ACCEPT.** All five selected changes pass the final composed-source, matched
three-trial benchmark, native/static and 27-Wasm actual-IC gates. The residual
workload costs and transient-memory limitation below remain explicit; this is
not a universal performance-win claim.

## Review priorities

The preceding round substantially reduced bounded clearing while leaving common
Map/Hash lookup controls unchanged. Three stable NodeStore cases at 10,000 entries
regressed by 1.329–1.949% in body instructions. Keep those sizes and operations in
matched controls; a single large-population win is insufficient.

Private-pool release batching may amortize repeated bitmap and publication work,
but native request counts do not attribute IC instructions or page charges.
Require current resource/slab/slot authority, exact reference release before
reuse, duplicate handling, partial-slab correctness, bounded progress and cursor
invalidation. A shared primitive must remain useful to independent collections.

Metadata/admission changes must reuse facts only within their proven lifetime.
Keep dynamic owner, incarnation, bounds and revision checks where the saved state
can change; avoid redundant static profile checks or broad field caches without
new evidence. Query discard, IC trap rollback and root upgrades remain unchanged.

Packed ordered Map mutations must preserve Rust ordering, old-value observation
before replacement, exact encoded-key behavior, compact-root promotion and slab
holes. Any fallback must occur before packed-leaf writes; earlier root promotion
or group setup is allowed. Variable/reference
profiles keep correct reference accounting. Radix parent-link publication may
reuse an ancestor slot admitted during the same traversal, provided the ancestor
remains live and unchanged; removing children still requires structural repair.

Candidate authors keep isolated patches. Review reuses existing focused helpers,
matched reporting and compressed evidence; the selected composition receives one
source freeze and the appropriate final repeated/native/actual-IC gates.

## Measurement tooling release

The [baseline pin](../../archive/artifacts/2026-10-17-round6/baseline.json),
`7058daefe3730893e638d62afee9e21b19a3f0ae3604f5a4f8a33cd7e33a4fa9`,
independently matches thirteen durable evidence inputs, 195 benchmark inputs,
415 live source files, 26 canonical/archived Wasms and the runner. The reporting
successor changes only round/pin labels and requires all three population sizes.
Its unchanged reader already requires a rectangular profile with both placements,
so every selected family receives 100, 10,000 and 100,000-entry controls. Fifteen
recorded offline tests pass; historical helpers and measured workloads are unchanged.
The initial pin is preserved separately; its successor changes only authorization
policy prose, allowing reviewed standalone screens before final root selection.
Replacing that pin in the reporter reconstructs the reviewed predecessor exactly.

The Radix native diagnostic is source-approved at
`0318055e2f5c748e0f0cf1b853299998d3bfeded8322ab079b26ba71e83d1704`.
Fresh directed trees exercise unchanged child links, capacity growth and unary
collapse in both placements. Counters surround the complete Write scope; an
independent survivor/count oracle runs afterward. Identical bytes before/after
provide native request evidence only, not IC attribution.

## Source review releases

The scratch [source and tests](../2026-10-17-round6/metadata) pass:
`0f98c5f0…a995` and `aa106c97…ef61b`. Only the default copying backend retains
its workspace's high-water length; reads and callbacks still receive exactly
the requested prefix. Failed reads expose nothing to the callback. Existing
callers use callback slices and workspace capacity, and direct-lending backends
are unchanged. Four tests exercise the default path, errors, nested access and
both storage placements; this review does not claim their execution.

Private-slot batch [source and tests](../2026-10-17-round6/allocator)
pass at `69cf4b47…ddd67c` and `4df00028…992643`. Slot authority, bitmap/list
transitions and reclamation remain immediate. Counters and resource revision
publish before return; Hash releases reference occurrences before enqueueing
addresses. The bounded queue allocates nothing during release. Tests cover mixed
classes, duplicate/stale/owner rejection, reuse, rollback and reference-bearing
Hash clears crossing queue boundaries. Actual rollback and performance gates
remain separate.

The Radix [candidate](../2026-10-17-round6/hash-radix/candidate.patch)
passes at `4fdbf06a…aa5bde0`: both output files reconstruct exactly from the
baseline. A saved ancestor slot remains initialized and unmoved while descendants
change. Equal-link publication can be omitted; changed links write only that
slot. Removing a child still follows ordinary occupancy and prefix repair, and
the final metadata publication invalidates cursors. Tests cover sparse/dense
slots, growth, overflow-prefix/root changes, duplicated references and rollback.

The packed Map [successor](../2026-10-17-round6/collection/candidate-v2.patch)
passes at `56ae3c3a…81d3f1d`. Fixed-key search uses the codec's Rust-order
comparison; fixed, reference-free mutation owns its encoded leaf before writes.
Existing compact promotion proves index space, while current slot offsets and
slab capacity govern reuse. Full/split or unsuitable-payload cases fall back
before mutation. Replacement preserves encoded-key semantics and observes any
old value before overwriting it. Tests cover reverse ordering, non-Clone keys,
holes, zero-width cases, swap decoding and large fixed-payload fallback. The
successor only clarifies a closure result type; the original patch is preserved.

The additional shared current-root [source and tests](../2026-10-17-round6/root-admission)
pass at `b0823d18…e5997b` and `ed1df3bd…c1e757`. Publication admits the complete
allocation identity; free clears persisted and cached roots before authority is
removed or storage reused. Fresh exact-root equality therefore replaces only
the live-start bitmap lookup. Header incarnation, owner, kind and initialized
extent still pass their existing checks. Non-root, replacement-publication,
free/reclaim and group paths retain bitmap admission. Tests cover former roots,
cache invalidation, address/incarnation reuse, owner/retirement/serial changes
and both backings. Deliberately altering only a raw image's root bitmap is no
longer detected by this read path; arbitrary raw-image integrity validation was
already outside the supported writer contract.

The separate native [range trace](../2026-10-17-round6/range-trace)
passes source review at manifest `96b6ec04…fa051`. Its collector records one
ordered event per backing request without recursive hooks or overlapping borrows.
All eight fixtures and 24 reference pins match the baseline. Its 4 KiB/64 KiB
range arithmetic describes native requests, not actual IC instruction charges.
Its recorded native run also passes review: eight cases, 132 values and 716
ordered events match the independently checked values, byte counts and bucket
arithmetic. The retry changed only a missing trait import; source/binary guards
and the pinned baseline remain explicit.

The existing two-Wasm lifecycle [fixture successor](../2026-10-17-round6/clear-qualification/source-ready.json)
passes source review at readiness `f499b3d7…d7315f`. Hash now crosses a full
64-address flush and a tail, then preserves eight survivors through KEEP.
Additional scalar Map and dense-parent Radix cases exercise packed replacement
and link relocation/collapse. Each checks a late trap, rollback, retry and
upgrade persistence. Release counts are derived coverage arguments, not runtime
instrumentation; this source release is not actual-IC execution evidence.

## Screen evidence

Scratch [052712 comparison](../../archive/artifacts/2026-10-17-round6/scratch/comparison/summary.json)
passes independent numeric and provenance review: all 2,940 cases reproduce
408 improvements, 147 ties and 2,385 regressions in both instruction intervals.
Every observed operation/population memory metric is unchanged; 324/6 unavailable
observations stay unavailable. This is one exploratory trial against three
baseline trials, so candidate repetition is correctly unspecified. Exact source,
26 artifacts, compiler inputs, unchanged workloads/runtime and cleanup match.

The worst relative body regression is retained AppendLog's 100k fold:
100,001 additional instructions (0.1980%). The largest absolute regression is
retained Radix's full clear: 929,654 (0.00588%) across 98 calls. Stable 100k get32
body gains are 6.73% for Map, 1.66% for HashMap and 11.76% for RadixMap, rather
than a universal lookup percentage. The root selected this small shared change
for combined qualification on these tradeoffs; final acceptance is recorded above.
The final [screen report](../../archive/artifacts/2026-10-17-round6/scratch/report.md),
`94c3fd08…3d7e6d7`, matches all displayed values and evidence hashes. Its native
gate records 114 passing executions, including four focused workspace tests.

Pool batch [053710 comparison](../../archive/artifacts/2026-10-17-round6/pool-batch/comparison/summary.json)
also passes all 2,940 numeric cases and source/artifact/protocol/cleanup checks:
81 improvements, 2,813 ties and 46 regressions in both intervals. All observed
memory metrics and nullable availability are unchanged. Full 100k Hash clearing
improves 2.670–2.676% across 98 calls; clear32 improves about 1%. The worst relative
body loss is retained HashMap's 100-entry remove, +86 instructions (0.0450%);
the largest absolute loss is +170 on 10k remove/take. Native qualification records
119 passes. The root selected this shared bounded primitive for combined
qualification; the single-trial screen does not replace the final gate.
Its final [report](../../archive/artifacts/2026-10-17-round6/pool-batch/report.md),
`578ebe80…20f588`, passes table/hash/prose review. Identical native diagnostics
show budget32 saves 33 reads/528 bytes and 66 writes/792 bytes per placement;
budget1 request counts stay unchanged. These counts support reduced repeated
bookkeeping, without attributing the measured IC savings to individual requests.

Packed Map [054332](../../archive/artifacts/2026-10-17-round6/packed-map/report.md) passes the
complete 1,098-case numeric/provenance/report audit: 394 improvements, 588 ties
and 116 regressions in both intervals. All 65,880 operation and 360 population
memory observations tie; full scans remain unchanged. The largest relative body
regression is NodeStore retained insertion at 100k, +1,250 instructions (0.1463%).
Native checks record 64 passes, including three packed-path tests. The root
selected it for combined qualification. Single-put figures describe the ordinary
fixture, not an isolated performance measurement of every split/tail position;
standalone percentages cannot be added to predict combined gains.

Radix parent [054624 comparison](../../archive/artifacts/2026-10-17-round6/radix-parent/comparison/summary.json)
passes 306 cases and provenance checks: 36 improvements, 222 ties and 48 losses,
with all 18,360 operation and 120 population memory observations unchanged.
At 100k, population drops about 30%, new put drops 14.18%/22.46% and full clear
drops 15.97%/15.43% in retained/stable placement. Point reads are unchanged.
The worst relative loss is retained 100-entry population (+1.004% body); the
largest absolute loss is retained 100-entry clear (+35,880). The root selected
this change for the combined gate. Removal-path elements grow from 16 to 32 bytes:
4,096 edges need 131,072 bytes of element storage before allocator overhead or
reallocation peaks. Committed snapshots do not measure this transient peak.
The final [report](../../archive/artifacts/2026-10-17-round6/radix-parent/report.md),
`8e4d3938…232be7eb`, and its identical native before/after diagnostic also pass.
All point reads and full scans are unchanged; native byte/request reductions
support the publication hypothesis without attributing individual IC charges.

Current-root [055038 comparison](../../archive/artifacts/2026-10-17-round6/root-admission/comparison/summary.json)
passes all 2,940 numeric cases and provenance checks: body 2,536 improvements /
404 losses; inner 2,535 improvements / 405 losses. All observed memory values
and unavailable metrics match. The worst relative body loss is stable Bloom
population at 10k (+0.5038%); the largest absolute loss is retained Set union at
100k, +4,571,693 (0.04659%) across 196 calls. The one inner-only residual is
retained Map retain32 at 100k: body −2, inner +10. Native checks record 128 passes.
The separate eight-case native trace removes exactly two one-byte copied reads
per case; it does not assign the different IC gains to a fixed per-read charge.
The final [report](../../archive/artifacts/2026-10-17-round6/root-admission/report.md),
`32ab2658…a7873979`, also passes all table, link and input-hash checks.

## Combined source release

The [composition](../../archive/artifacts/2026-10-17-round6/combined/composition.json),
`31c8838b…1ee751`, passes independent sequential replay of eight exact patches
from the baseline. All 17 outputs match the current source; the sole overlapping
Store file preserves both constituent proofs. The [qualification freeze](../../archive/artifacts/2026-10-17-round6/qualification-final/source.json),
`0dceed7e…ebab38`, matches all 341 live/archive inputs with only the declared
changes. This releases full repeated/native/actual-IC qualification; it does not
predetermine its outcome.

The first broad native run found an obsolete shared error-string expectation in
`tree_access.rs`: packed search rejects a missing fixed leaf body before the
owned cursor decoder does. The [test-only successor](../2026-10-17-round6/collection/corruption-expectations/candidate.patch),
`37eb6a12…b9e7c9b`, preserves exact rejection checks for all six corruptions, both
paths and both placements. Only the inconsistent leaf's search error changes;
production code is unchanged. The [successor lineage](../../archive/artifacts/2026-10-17-round6/test-expectation-successor.json)
passes: the other 339 `ver1` inputs are identical; the 341st input is the
byte-identically relocated freeze helper. All 341 current/archive hashes match
`05eea397…caab74`; final composition `29314bcd…0d54f` adds only this test.
The focused rerun and fresh complete native/static gate pass. The broad total
is 1,199 overlapping executions (748 + 4 + 166 + 281), with three existing ignored
docs; the additional seven focused tests are excluded. Actual-IC qualification
is recorded below.

## Final matched benchmark

The [055802 comparison](../../archive/artifacts/2026-10-17-round6/final-comparison/summary.json),
`6923e752…ac4818`, passes independent recomputation and provenance review for
8,820 samples / 2,940 cases. Body costs improve in 2,563 cases and regress in 377;
inner costs improve in 2,560, tie in three and regress in the same 377. Instructions,
steps and committed-memory values repeat exactly across all three trials. All
177,696 available operation-memory and 1,584 population-memory comparisons tie;
324 and six unavailable observations remain unavailable. Source, 26 Wasms and
compiler closures, complete shard coverage, unchanged harness/runtime and cleanup
are verified. Standalone percentages are not added to predict combined behavior.

The largest relative loss is retained Radix population at 100 entries: +0.9751%
body / +1.0053% inner. The largest absolute loss is retained Hash population at
100k: +3,839,414 body instructions across 196 calls. Retained full-scan costs and
small replacement losses remain in the complete residual table. These bounded
tradeoffs support accepting the measured performance improvement alongside
the successful fresh correctness/lifecycle gates below. Committed snapshots
do not measure the enlarged transient Radix removal path or allocation traffic.

## Actual lifecycle qualification

The [new-collection 12-Wasm campaign](../../archive/artifacts/2026-10-17-round6/new-collection-qualification/qualification.md)
and [dedicated two-Wasm campaign](../../archive/artifacts/2026-10-17-round6/clear-qualification/qualification.md)
pass independent source/archive, artifact, compiler-closure, execution and cleanup
review. Eight ordinary collection cases verify query discard, trap/retry and KEEP;
distinct V1/V2 artifacts verify Hash/Radix conversion. Dedicated checks exercise
64-slot batches plus tails, exact survivor/reference counts, late clear traps,
packed Map writes and dense Radix parent-link changes through retry and populated
KEEP. Active private slots/bytes and retired resources end at zero; the intentional
warm pool reserve is 77,824 bytes.

These prove exact stable-image rollback and retained logical state, counters and
capacity, not equality of the entire transient Wasm image. Queue occupancy and
parent geometry are derived from the reviewed fixture/source; this is not extra
runtime instrumentation or a claim of separate query-clear/ordered-Set coverage.
The one-test successor does not alter any measured product or fixture inputs.
The fresh [shared 13-Wasm campaign](../../archive/artifacts/2026-10-17-round6/qualification-final-retry/qualification.md)
also passes. Independent checks match 341 live/archive inputs, 330 inputs in each
before/after build guard, all 51 actual/archive artifact entries, runner/PocketIC
identities and both completed execution/cleanup receipts. The reports verify
generated hooks, nested conversion, cached Store growth, query discard, callback
and checked-out Store rollback, retry, KEEP and sparse addresses above 4 GiB.
Actor installation uses 4,103,466,267 instructions over three rounds; late failure
restores the old binary and both backing images. Same-geometry nested lookup is
953,351 instructions with or without 8,192 pending retirements.

The [execution](../../archive/artifacts/2026-10-17-round6/qualification-final-retry/execution.json),
`1a044d54…735195`, and [provenance](../../archive/artifacts/2026-10-17-round6/qualification-final-retry/execution-provenance.json),
`53402464…76a2cc`, complete the final gate. No source, correctness, measurement
or cleanup blocker remains. Native counts overlap, and correctness probe costs
are not collection-throughput benchmarks. Documentation-only final promotion
does not require rerunning these unchanged gates.
