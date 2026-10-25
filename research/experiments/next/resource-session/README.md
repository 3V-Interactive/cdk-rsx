# Operation publication and checked-resource reuse

16 October 2026. Isolated experiments against the final format-6 Store. **Do not
integrate either variant as a performance optimization.** Revision publication
batching is effectively neutral; reusing an active-resource validation proof
barely changes reads and makes the measured writes slightly slower. These
experiments preserve the application model and collection algorithms. Their
negative result directs the next effort toward representation, page locality,
direct access and persistent allocation, rather than shaving existing checks.

No production source was changed. The copied source trees and patches are
experimental evidence, not a supported alternative Store or compatibility layer.

## Experiments

1. **Publication only.** `mutation()` establishes an explicit nested operation
   boundary. Revision-only persistent writes are deferred until its outermost
   successful return, or superseded by a subsequent metadata publication. Cached
   revisions advance immediately; all allocator, graph and resource lifecycle
   entry points flush before using persisted descriptors. Full metadata, payload,
   allocator and retaining-edge updates remain immediate. One pending revision
   slot avoids an allocation or journal. There is no destructor publication,
   undo buffer or local rollback.
2. **Publication plus checked-resource reuse.** Add an exact `ResourceId` proof
   that the last resource is active and belongs to this Store/owner. Reuse it
   while looking up its descriptor; every lifecycle descriptor save invalidates
   the proof by slot. Immutable Read scopes move namespace validation to cache
   misses because their cache key already contains the complete identity. This
   combines three small access-path changes; it is not a test of a fully
   redesigned typed operation-capability interface.

The checks on block bounds, allocation incarnation, live-start authority,
resource ownership, reference relationships and collection framing remain.
Allocation, freeing and graph mutation are otherwise the same implementation.
The Map B+ tree and Deque radix/chunk algorithms are unchanged. Both retained and
stable memory use the normal rooted bench services and cdk-rsx scoped APIs.

## Actual IC measurements

The runners compare the exact previously qualified final baseline Wasm files
against each experiment, installed on PocketIC 16.0.0 application subnets. The
server SHA-256 is
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
There are 10,000- and 100,000-entry cases, three independent trials per case and
both placements. All 504 observations verified their contents/results. Every
body and loop instruction count is identical across the three repeats. Capacity
and Store allocation statistics equal the corresponding baseline in every case.

| Experiment | Distinct cases | Best body change | Worst body change |
|---|---:|---:|---:|
| Map, publication only | 28 | -0.022% | +0.023% |
| Map, publication plus checked-resource reuse | 28 | -0.101% | +0.176% |
| Deque, publication plus checked-resource reuse | 28 | -0.558% | +1.207% |

Negative means fewer instructions; positive means more. These are instruction
counts, not elapsed-time measurements or statistical confidence intervals.

Selected 100,000-entry results for the combined variant, body instructions per
operation:

| Collection / operation | Placement | Baseline | Experiment | Change |
|---|---|---:|---:|---:|
| Map build | retained | 160,695.35 | 160,865.85 | +0.106% |
| Map build | stable | 163,469.57 | 163,640.06 | +0.104% |
| Map hit, 32 probes | retained | 176,859.72 | 176,782.09 | -0.044% |
| Map hit, 32 probes | stable | 183,991.56 | 183,913.94 | -0.042% |
| Map hit, one probe | retained | 769,959 | 769,795 | -0.021% |
| Map hit, one probe | stable | 615,709 | 615,545 | -0.027% |
| Map insert, 32 probes | retained | 205,984.25 | 206,155.50 | +0.083% |
| Map replacement, 32 probes | retained | 364,549.97 | 364,710.44 | +0.044% |
| Deque build | retained | 12,527.44 | 12,669.27 | +1.132% |
| Deque build | stable | 12,471.37 | 12,613.20 | +1.137% |
| Deque append, 32 items | retained | 32,747.47 | 32,898.16 | +0.460% |
| Deque append, 32 items | stable | 34,945.94 | 35,096.62 | +0.431% |
| Deque remove, 32 items | retained | 24,178.66 | 24,336.38 | +0.652% |
| Deque remove, 32 items | stable | 26,633.19 | 26,790.91 | +0.592% |
| Deque read, 32 dispersed items | retained | 140,765.66 | 140,701.78 | -0.045% |
| Deque read, 32 dispersed items | stable | 135,350.75 | 135,286.88 | -0.047% |

The publication-only native trace removes one 8-byte persistent write from a Map
scalar replacement: four writes / 512 bytes become three / 504 bytes. Logical
reads, transient allocations, and the Cell/Deque trace cases are unchanged. This
is an already-open native raw-Store diagnostic, not an IC measurement.

The absolute counts show why the branch-level savings do not matter enough:
combined proof reuse saves 164 body instructions on a single Map or Deque read,
where the measured body costs hundreds of thousands. This is not attribution of
the remaining instructions to any particular page fault or metadata component.

## Counter and workload boundaries

Both runners retain the existing benchmark workloads and verification:

- `performance_counter(0)` body deltas include root scoped access and finalization,
  but exclude Candid request decoding/reply. Separate inner deltas exclude scope
  opening/finalization and include ordinary collection work.
- Map construction uses the same shuffled full-width `u64` keys and `u64` values,
  1,024 keys/message and 64-operation inner counter chunks. Deque construction
  appends consecutive `u64` values, 512 items/message.
- Each point workload restores an identical populated canister snapshot. A
  single-probe call captures first access in a new execution. A 32-probe call
  shares its scope and any repeated regions; it is not a universally warm-cache
  measurement. No unmeasured data warming is added.
- Map covers hits, misses, inserts, replacements and deletions. Deque covers
  single/dispersed reads, misses, append, pop and bounded scan.
- No mo:fast ratio is inferred here. These are matched current-Store comparisons.

## Correctness review and qualification limits

The publication-only variant passed 344 native Store test executions; the final
combined variant passed 345, including its new lifecycle-proof test. These counts
include unit/integration/doc-test executions, not unique behavioral claims.

Read-only peer review identified an important deferred-publication bug: descriptor
cache eviction could reload the old persisted revision. The implementation now
overlays the pending revision on cache misses. The final test forcibly evicts the
pending resource before asserting immediate and final revision monotonicity.
The first archived variant has that implementation fix, but its original test did
not force eviction of the cache's permanent first entry; the final regression
corrects the test as well.

The final variant also checks operation-depth balance when a Store write scope
ends and rejects a leave underflow. A lifecycle test verifies that saving a
retired descriptor invalidates the active-resource proof and restores ordinary
retired/stale rejection. Review found no additional invalidation hole. These are
trusted infrastructure hooks, not a proposed application API.

These tests and benchmarks do not constitute a shipping qualification. The IC
cohort uses scalar values, and no new IC upgrade, rollback or handle-bearing
cohort was run for these rejected experiments. Existing native graph/handle tests
ran with the variants. Full byte-layout redesign, stable fetch coalescing,
long-lived host caches, typed block capabilities and compact object arenas are
separate hypotheses not refuted by this narrow result.

## Evidence and reproduction

- [All case summaries](summary.json), including body/inner deltas and memory equality.
- [Publication Map raw results](bench/results/operation-publication.json).
- [Checked-resource Map raw results](bench/results/checked-resource-map.json).
- [Checked-resource Deque raw results](bench/results/checked-resource-deque.json).
- [Publication source snapshot](publication-source.tar.gz) and [patch](publication.patch).
- [Final source snapshot](proof-source.tar.gz) and [patch](proof.patch).
- [Native publication trace](store-trace.csv).
- `publication-manifest.json` and `proof-manifest.json` preserve source digests;
  each raw result embeds its exact source manifest, runner digest, installed Wasm
  digests, toolchain banner and server digest. `evidence-manifest.json` hashes the
  saved evidence. Final Wasm files are under `bench/artifacts/`.

From the repository root, `bash research/experiments/next/resource-session/build.sh`
builds the final Map variant and `build-deque.sh` builds Deque, using the existing
qualified `cdk-rsx-wasm` transformer and main pinned toolchain. Run
`fingerprint.py` after building. Set `TMPDIR` to this experiment's `tmp` directory,
`BENCH_SIZES=10000,100000`, `BENCH_TRIALS=3`, and run its native
`cdk-rsx-map-bench-runner`; for Deque run `collections` with `BENCH_KINDS=deque`.
Set distinct `BENCH_OUT=results/<name>.json` paths. `summarize.py` verifies and
summarizes the preserved cohorts. The first variant can be reproduced by
extracting its frozen source snapshot into another directory inside this repo
and adjusting the explicit experiment paths in its build script.
