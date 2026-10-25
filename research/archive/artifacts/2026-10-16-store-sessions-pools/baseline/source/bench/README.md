# IC collection benchmarks

Latest focused result: [100,000-record lookup, single insertion and iteration,
16 October 2026, 18:12 UTC](../bench-2026-10-16-181253.md). It includes the
matched consumed-output mo:fast comparison and upstream point-operation controls.

Current typed-object implementation: [16 October 2026, 17:38 UTC](../bench-2026-10-16-173800.md).
The [module-fields canister](module-fields/README.md) measures generated private
module fields through two startup-injected services sharing one opaque child.
Its matched baseline/final cohort includes full root scope costs, preserved
neighbors and actual retained/stable backing; it complements collection benches
whose handles are bound directly at startup.

The focused populated-Map suite runs separately:

```sh
bash bench/run-map-search.sh
```

Every measured call starts with **100,000 existing records**, restored from the
same snapshot. It samples single exact hits, misses and new-key inserts at
multiple positions, plus inclusive seeking followed by 32/128 entries or keys
and ascending predicate find. An insertion ends at 100,001 records. Construction
is outside these intervals. The spaced-key fixture permits interior insertions
and differs from the older dense-key fixture below.

Seek measurements include the initial descent, result collection and an ordered
checksum consuming every returned key/value inside the timer. This prevents
deferred tuple payload reads from escaping the Motoko interval. Empty and partial
pages have separate results. Both intervals still exclude Candid encoding and
runtime work outside their counters; neither measures complete message cost.
Upstream controls use their archived point-operation endpoints only.
See [search semantics](../research/2026-10-16-map-search-semantics.md) and the
[runner](runner/src/bin/map-search.rs).

Pre-implementation architectural investigation: [16 October 2026, 17:13 UTC](../bench-2026-10-16-171312.md)
— fresh matched mo:fast measurements and isolated Store alternatives. This is a
research report, not a new production implementation. It separates first/repeat
access, typed-layout lower bounds, real Store variants and unsuccessful changes.

Previous shared-layer comparison: [16 October 2026, 16:48 UTC](../bench-2026-10-16-164814.md)
— 846 collection observations and 336 Map/control observations per side, three
trials per case. Includes instruction and memory tables, improvements and regressions.
The combined report includes native Store diagnostics and separately qualified
historical mo:fast Map/Set/Queue/HistoryRing references. The
[current standalone Map comparison](../bench-2026-10-16-173913.md) includes the
upstream controls. The [intermediate Store pass](../bench-2026-10-16-163407.md)
records the write regressions that prompted the final shared publication,
encoding and transient-allocation changes. Services bind at startup; each root
access scope still reopens Store with fixed anchor checks. The body counter
includes that opening work; the operation-loop counter excludes it.

Each cdk-rsx benchmark canister has its own crate: [map-retained](map-retained/)
and [map-stable](map-stable/). Both use ordinary root memory and the same public
bound `Map<u64, u64>` service API. Root modules only attach and bind memory;
measured operations live in [the shared map service](common/map_service.rs).
Services are created at startup. Only the collection's storage placement differs.
Unmodified upstream CDK benchmarks live separately in
[../cdk-rs-bench](../../cdk-rs-bench/README.md).

Run from the icrustmem repository root:

```sh
bash bench/run.sh
```

The build uses the repository's pinned Rust compiler, wasm64 profile and Wasm
preparation tool, and the existing `ver1/tmp/pocketic16/pocket-ic` server
(PocketIC 16.0.0). `ver1`'s local Rust toolchain must already be installed.
The sibling upstream workspace and its lockfile are read-only inputs; upstream
build products stay in this repository under `bench/target/upstream` and
`bench/artifacts/upstream`. The runner checks
the server version, compiler agreement, installed module hashes and source hashes.
No deployed/network canister is used. These open benchmark endpoints are test
fixtures, not application authorization examples.

Default sizes are **100, 1,000, 10,000 and 100,000 entries**, with three fresh
canister trials per implementation and size. For a quick run:

```sh
BENCH_SIZES=100 BENCH_TRIALS=1 BENCH_OUT=results/pilot.json bash bench/run.sh
```

`results/rust.json` contains raw observations and provenance; `summary.csv`,
`memory.csv` and `REPORT.md` contain the current rendered run. The report generator
also preserves a dated results directory and writes a `bench-<UTC datetime>.md`
comparison at the repository root. A failed run remains marked `running` and
cannot be rendered as a completed result. Dated output is immutable: the renderer
refuses to overwrite an existing timestamp; a new run receives a new timestamp.

## Workloads and correctness

The key population and deterministic shuffle reproduce the archived mo:fast
mutable-map/direct benchmark: `Nat64`-compatible keys alternate across the
unsigned 64-bit midpoint, then use a seeded Fisher–Yates shuffle. Values are the
key's ordinal (`u64` here, `Nat` in Motoko). The shared [protocol](protocol/src/lib.rs)
defines the workload, not a storage adapter.

- Construction inserts the complete population, using messages of at most 1,024
  keys. RSX shares one write scope across the message; 64-key chunks only group
  loop measurements. Earlier reports used separate 64-key scopes, so measured
  changes do not isolate binding overhead. All four implementations receive identical message boundaries.
- Point batches measure 32 present lookups, 32 absent lookups, 32 new inserts,
  32 replacements or 32 deletions. A separate single present lookup exposes the
  cost hidden by batch amortization. This single probe is the first shuffled
  key, not an average over independently opened lookups for every key.
- Every point workload restores the same populated canister snapshot. No mutation
  workload inherits another workload's changes. Snapshot restoration does not
  promise cold host pages or cold implementation caches.
- The harness checks all values after construction. Each point workload checks its
  probes and expected final length. Reads use update entrypoints, matching the
  archived Motoko benchmark execution mode.

Both **body** and **loop** instruction deltas use `performance_counter(0)`.
Body includes scoped root access and write-scope finalization. Loop excludes those
boundaries but includes map lookup, codecs, allocation and ownership work inside
map calls. Guards, Candid decode/reply, flag allocation, install, snapshots,
verification and final IC accounting are outside these timers. These are not
full-message billed instructions, execution latency or cycles.

The public APIs have different guarantees: RSX includes graph ownership and
resource-lifetime machinery. Upstream insertion returns an old value when replacing;
RSX `put` discards it. The comparison measures these actual storage APIs, not an
isolated B-tree algorithm. Repeating a deterministic trace measures reproducibility,
not diverse random workloads. Variable-size records, nested modules, upgrades,
ranges and alternative collection designs are not covered by this suite.

## Memory measurements

Management-canister status supplies committed **Wasm and stable capacity** in
bytes, before construction, after construction and after point workloads. The
report shows absolute capacity and its increase over an initialized empty map.
The logical key/value payload is 16 bytes per entry.

RSX's allocator counters include rounded allocated blocks, allocation groups,
resource counts and per-storage exposed bytes. Group reservation overlaps block
allocation; they must not be added. The retained arena excludes the 16-MiB Wasm
prefix; total Wasm capacity includes that prefix. The upstream MemoryManager's
default bucket is 128 Wasm pages (8 MiB), so small maps can fit within an initial
reservation without increasing capacity. A zero delta is not zero memory use.

Live heap bytes, transient peaks, page faults and dirty-page counts are not
available from these counters. Upstream live B-tree allocation is not reported.

## Archived mo:fast reference

[reference/mo-fast](reference/mo-fast/) contains selected immutable samples,
source/harness files and an import manifest with hashes. The source repository is
read-only. To repeat the import from its existing archive:

```sh
python3 bench/tools/import-mofast.py
python3 bench/tools/import-mofast-collections.py
```

The imported cohort has 1,000, 10,000 and 100,000 entries and build/lookup/insert/
delete operations, with three samples each. Missing sizes and operations remain
missing; no results are interpolated. It used PocketIC 10 and method-local maps,
not actor-root-attached persistent maps. Its point setup may already pay page
access costs that a fresh Rust point message incurs. Its synchronous counter-1 interval also
includes three RTS-stat reads. Its allocation, heap-size and max-live deltas are
reported separately from Rust memory capacity. Import provenance records the
actual compiler/source hashes, including the archive's dirty-source state.

[reference/mo-fast-collections](reference/mo-fast-collections/) additionally
preserves the matching historical Set rows and Queue/HistoryRing round-two
captures, their harnesses and available raw trial metadata. The combined
before/after report separates these historical ratios from matched RSX changes.
Queue construction has 10,000/100,000-entry references; Ring has 100,000-entry
fill/overwrite references. Set distributions and Ring batch sizes differ from
RSX; the report states those limitations. Missing operations remain missing.

## Other collection canisters

Each of `set/`, `deque/`, `history-ring/`, `append-log/`, `node-store/`, `rtree/`,
`cell/` and `blob/` is a separate canister crate. The build script produces both
retained and stable variants. Their roots only attach memory and bind the
collection service; timed operations use ordinary scoped views. These services
bind collection identities once to isolate collection-layer costs. They do not
measure an application module's record selection on every operation.

```sh
BENCH_OUT=results/map-before.json bash bench/run.sh
BENCH_OUT=results/collections-before.json bash bench/run-collections.sh
# After implementing and testing a change:
BENCH_OUT=results/collections-after.json bash bench/run-collections.sh
BENCH_OUT=results/map-after.json bash bench/run.sh
python3 bench/tools/compare-collections.py \
  bench/results/collections-before.json bench/results/collections-after.json \
  bench/results/map-before.json bench/results/map-after.json
```

The comparison writes immutable raw copies and a repository-level dated table
report. It verifies matching workloads, trial counts, toolchains, server hashes
and unchanged timed benchmark source/build settings. `--check-only` validates
the inputs without publishing a report. To include the native Store diagnostic,
pass `--store-before <CSV> --store-after <CSV>`; its structural counts remain
separate from IC instruction measurements. The report lists every measured RSX
regression above 0.5%, retains all detailed rows, and archives the historical
mo:fast references used for its separately qualified comparison.

Run the Map and collection build/run scripts sequentially: they share artifact
provenance files. Freeze all measured source/config files during each run so the
end-of-run fingerprint verifies the actual artifacts. Documentation-only edits
are not part of these fingerprints.

Keep historical reports intact. Defaults are three trials at 100, 10,000
and 100,000 entries (Cell/Blob: payload bytes). `BENCH_SIZES`, `BENCH_TRIALS` and
`BENCH_KINDS` can select a shorter diagnostic run; matched comparisons must use
the same cohort. Supported sizes are 64–100,000.

| Collection | Current workloads |
|---|---|
| Set | Shuffled dense build, contains hit/miss, insert, remove |
| Deque / Queue alias | Append, distributed indexed reads, FIFO removal, bounded page |
| HistoryRing | Fill to capacity, sequence reads, overwrite/eviction, bounded page |
| AppendLog | Append, absolute reads, prefix pruning, bounded page |
| NodeStore | Insert, access by actual opaque IDs, edit, remove, bounded scan |
| RTree | Shuffled grid build, exact/absent point search, insert, remove |
| Cell | Variable bytes: get, replacement, one growth, one shrink |
| Blob | Chunked construction/seal, bounded ranges and prefix read |

Every populated state is fully checked before timing point operations. Each point
operation restores that state and checks results and final length afterward.
The installation verifies actual placement of every resource in the collection;
`declared_placement_stable` reports the build configuration. Snapshots do not
promise cold replica pages.

Cell growth doubles the payload and shrink halves it, each once per restored
snapshot. Shrinking retains Cell
allocation capacity. Ordinary replacement repeats 32 times. Preparing its owned
replacement buffers is outside the instruction timer, but may grow Wasm capacity.
Collection result allocation and NodeId encoding are inside timing. Blob range
width is `min(size, 256)`; its prefix length is `min(size, 16000)`. These are not
full scans at larger sizes. RTree window overlap and multi-level Blob indexes
remain unmeasured. No cross-collection instruction ratio isolates algorithm cost.

The native spatial diagnostic is deliberately a raw-Store microbenchmark:

```sh
source ver1/tools/env.sh
cargo run --manifest-path ver1/Cargo.toml -p cdk-rsx-bench --release --bin spatial
```

It checks six geometries against brute-force intersections after reopening and
reports logical node visits, not IC instructions. It supplements the real
canister suite; it cannot establish billed cost or replica page behavior.

The native shared-Store diagnostic counts backing requests and temporary native
allocations for Cell, Deque and Map, with an already-open Store and fresh access
scopes:

```sh
source ver1/tools/env.sh
cargo run --manifest-path ver1/Cargo.toml -p cdk-rsx-bench --release --bin store_trace
```

It uses the native System allocator, not the canister allocator. Requested bytes
are not live heap, copy volume or IC instruction costs. See the
[Store/Motoko investigation](../research/2026-10-16-store-vs-motoko-fast.md) for
recorded results, provenance, shared-layer findings and their limits.
