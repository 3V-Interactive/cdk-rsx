# IC collection benchmarks

Read the [measurement guide](measurement.md) before comparing results. Lead
application-performance comparisons with complete generated-endpoint metered
instructions. Body/hot timers are profiling intervals, raw entry probes are
separate diagnostics, and cycle debits are a separate metric.

The [typed app scenarios](app-scenarios/README.md) measure transfers, cart
checkouts and previews across several maps using normal public endpoints. Run
`bash bench/app-scenarios/run.sh` for complete endpoint averages over distributed
requests, success/duplicate/rejection checks, memory capacities and Wasm sizes.
The [first qualified report](../bench-2026-10-18-141550-app-scenarios.md) covers
100, 10,000 and 100,000 accounts with separate inventory and receipt maps.
The historical [matched target report](../bench-2026-10-18-143100-app-targets.md) compares
wasm32 and wasm64 on identical source, populations and requests. Its large case
contains 210,000 records across three maps, with 32 distinct measured requests
per operation. The [representative Map report](../research/2026-10-18-representative-map-traces.md)
uses three independently seeded traces of 1,024 calls per operation at 100,000
entries; those results are complete endpoint averages as well.

Measurement coverage differs by harness:

| Harness | Complete endpoint instructions | Component counters | Collection scope |
| --- | --- | --- | --- |
| `app-scenarios/run.sh` | Yes | No separate body timer | Several maps in typed application operations |
| `four-way/run.sh` | Yes, including representative traces | Body and admitted loops | Retained/stable Map, heap and upstream controls |
| `run.sh` | Yes | Body and inner-operation intervals | Broad 13-family encoded collection API catalog |
| `retained-native/run.sh` | **No** | Scoped body and admitted loops | Native retained Map/HashMap/Vec and controls |

The broad API catalog uses the same shared observer as the four-way suite.
A real no-op precedes each measured sequence; per-step memory diagnostics for
multi-message cases and population run in a separate replay, with matching
outcomes and final memory. The 100-record first trial also compares original
and observed endpoints, including body/inner counters and committed memory.
Native retained families remain outside that catalog. Historical body-only
reports remain component evidence and must not be relabelled as complete calls.

The [matched four-way Map suite](four-way/README.md) compares the current RSX
retained and stable Maps, ordinary heap BTreeMap and upstream IC stable structures.
Run `bash bench/four-way/run.sh` to build the canisters and produce dated tables
for 100, 10,000 and 100,000 entries: first lookups, loops, 32 separate calls,
inserts, scans, memory and actual upgrades. Its default automatically includes
the whole-wrapper instruction observer; `bench-*-whole-instructions.md` is the
primary normal-endpoint instruction table. The companion `bench-*-four-way.md`
retains component timings, cycles, raw diagnostics and upgrade evidence. The
auxiliary upstream heap control and fixed-stack diagnostics help distinguish
storage from runtime/transport effects without replacing ordinary calls.

The separate [direct retained campaign](retained-native/README.md) compares native
Map/HashMap/Vec against encoded storage, identical algorithms on ordinary heap
buffers and Rust standard collections. Run `bash bench/retained-native/run.sh`.
It includes lifecycle qualification and separates whole scoped operations from
admitted hot loops; the existing suite below remains the encoded-family catalog.
Its [consecutive-call comparison](retained-native/consecutive-2026-10-18.md)
also measures 32 separate updates and 32 same-key lookups inside one update,
with endpoint-body instructions separated from whole-update cycle debits.
This separate harness does not automatically measure whole-wrapper instructions.
The [key-distance comparison](retained-native/key-distance-2026-10-18.md) tests
repeated, neighboring and widely separated keys in a 100,000-entry map, including
matched first-access and warmed lookup intervals.

Run the complete scoped collection API suite from the repository root:

```sh
bash bench/run.sh
```

Launchers select the benchmark checkout at runtime with `RSX_BENCH_ROOT`.
When invoking a runner directly, set that variable to its `bench/` directory or
run from that directory. A runner reused from another worktree must load the
current checkout's artifacts and source manifest, not its build-time path.
The API shard launcher sets this explicitly for every worker; output containment
and source/artifact verification remain enforced.

The [selected bulk-construction results](../bench-2026-10-18-bulk-comparison.md)
separate matched preservation from new API coverage. The selected SDK's complete
current catalog has 3,072 cases / 9,216 samples: eleven families have verified
byte-identical measured artifacts, while HashMap and HashSet use a fresh selected
canonical run. This disjoint selection does not rewrite either original run.
The [implementation record](../research/2026-10-18-bulk-construction.md) records
migration gains, explicit small residuals and rejected experiments.

One command builds fresh wasm64 canisters and runs Map, Set, Deque, HistoryRing,
AppendLog, NodeStore, RTree, Cell, Blob, RadixMap, HashMap, HashSet and BloomFilter
in PocketIC, in both retained and stable memory. Defaults are **100, 10,000 and
100,000 records, three trials**; Cell and Blob sizes denote payload bytes. Bloom
sizes denote configured expected capacity; its actual inserted-key population is
recorded separately. The expanded default matrix contains 9,216 samples. By default, up to eight independent PocketIC instances run
collection/placement/size groups concurrently, with all trials kept within each
group. `BENCH_JOBS` selects another positive worker count, up to the number of
selected groups; large Map and Set groups enter the queue first. Build pipelines
that share `bench/target` run separately: the historical qualification builder and
the canonical builder share replaceable Candid-tool outputs. Their measurement
workers use independent PocketIC instances and may run concurrently. A shorter,
explicitly labeled run is:

```sh
BENCH_SIZES=100 BENCH_TRIALS=1 bash bench/run.sh
```

`BENCH_KINDS=map,set` and `BENCH_PLACEMENTS=retained` further select a diagnostic
configuration. Supported sizes are 64–100,000. Every selected configuration must
still cover the complete reviewed case catalog for its selected collections.
The [API inventory](api-coverage.json) classifies scoped methods, iterator
adapters, measured constructors and trusted author/lifecycle operations outside
the app-facing timing denominator. The source-aware
[coverage check](tools/check-api-coverage.py) rejects missing methods or cases.

Each invocation creates an immutable `bench/results/<UTC>/` directory containing
the requested execution plan, individual worker evidence, and `merged/api.json.gz`,
source/archive and artifact hashes,
instruction and memory CSVs, and a report. It also writes `bench-<UTC>.md` at the
repository root. Failed runs retain an explicit failure and partial evidence;
they cannot be published as complete results. An append-only recovery journal is
kept for failed runs and removed after successful publication. Baseline NodeId
arrays are recorded by count and SHA-256 after full address/content verification;
their actual identities are retained by the driver for operation oracles.
The merger requires every requested group exactly once and preserves its input
hashes; a failed worker cannot shrink the requested matrix. Instructions and
per-canister memory are the measured quantities, rather than host elapsed time.

The primary API tables show complete synchronous generated-endpoint instruction
means, per-unit means with explicit denominators, and separate observed cycle
debits. Original function bodies and memory layout are unchanged by the observer;
its small counter/global bookkeeping overhead is included. Body and inner
medians remain profiling columns.

Every API case restores the same populated snapshot. Untimed preparation and
verification are recorded separately. Bounded mutation steps report individual
body counters as well as aggregate work. Body instructions include scoped
access and finalization; inner instructions include workload dispatch through
`Request.operation`, module-field access, collection work and output/checksum
consumption. Candid, request construction,
snapshot controls and verification are outside both counters. Reads execute as
updates with immutable scoped access for consistent IC instruction accounting.
Complete generated-endpoint instructions are unavailable in this catalog; its
body/inner totals must not be presented as whole-call instruction costs.

The report's **Messages** column counts separate measured update calls, each with
its own commit. Bounded clear/copy workloads deliberately span such calls; this
is different from IC deterministic time slicing, which can pause and resume one
execution across scheduler rounds while its per-message limit still applies.
See the [message and DTS explanation](../ver1/docs/benchmarks.md) for details.

The expanded 13-family suite establishes a new baseline with absolute tables.
Its runner/protocol differ from the separately frozen nine-family optimization
campaign below; the new data structures have no historical improvement ratio.
Hash and Radix maps use shuffled integer ordinals with value equal to key. Radix
encodes those keys as big-endian bytes. The older BTree Map trace differs, so
similarly named operations are not automatically a matched comparison.

Radix `corpus32_` cases additionally prepare a fixed 32-key text/binary prefix
corpus outside timing; the size column still names the numeric main-map cohort.
Hash `insert_partition_boundary_probe` inserts key 100123, which causes the
independently selected local leaf split only in the 100,000-key cohort. Exact
hash-collision chains are correctness-qualified separately; this uniform-key
benchmark does not claim to measure their worst-case cost.

Bloom reports unknown cardinality (`State.entries = None`), with separate
capacity, bit-capacity, occupied-bit and block counters. Positive absent-key
queries are reported as observed false positives on the fixed trace. They do
not become exact membership or a universal false-positive guarantee. Its epoch
clear resets membership while retaining allocation; the harness verifies both.
Exact collections report `State.entries = Some(len)`.

Canonical merged evidence uses deterministic gzip to stay below repository
file-size limits. Reports hash and archive the exact compressed bytes; worker
JSON remains temporary execution evidence. The tools read both JSON and JSON.gz
inputs, so historical records remain valid without recompressing them.

Every timed step captures committed memory before and after: live/retired
resources, allocated blocks and bytes, private slots, pool and group reservations,
Store high-water/exposed bytes, and IC Wasm/stable capacities. Net changes are not
allocation traffic; the largest observed committed snapshot is not an intra-call
peak. Those unmeasured metrics remain explicitly unavailable. Cell owned-value
conversion and NodeId encoding/decoding are included in the operation interval.

Current services own private versioned module memory; roots contain only opaque
attachments and startup wiring. Historical direct-handle fixture results do not
isolate the same application field-access overhead, so body differences should
not be attributed entirely to collection algorithms.

Current benchmark canisters import structures from `cdk-rsx-collections` and
contracts/bindings from `cdk-rsx-store`. The split preserves the ordinary scoped
application pattern; it does not introduce a raw fast path for benchmarks.
[Extraction qualification](../research/2026-10-16-collection-crate-boundary.md)
tracks matched final-artifact checks separately from earlier frozen reports.

Latest complete API result: [17 October 2026, 14:15 UTC](../bench-2026-10-17-141508.md).
The [matched comparison](../bench-2026-10-17-141508-comparison.md) covers all
13 families, 8,820 verified samples, 2,940 cases and 78 cohorts against the
[11:46 baseline](../bench-2026-10-17-114639.md). All three instruction, full-step
and memory trials repeat exactly. Both measured intervals improve in 524 cases,
remain unchanged in 2,324 and regress in 92. Every available operation and
population memory metric is unchanged; unavailable Bloom values remain null.
All 92 residuals are retained in the comparison.

At 100k entries, HashMap new insertion improves 3.57% retained and 3.19% stable
in body instructions; population improves 34.63% and 32.54%. Map edit improves
17.55% and 36.37%, NodeStore edit 13.51% and 48.65%, and Radix insertion batches
18.72% and 17.93%. RTree batch removal improves 2.73% and 3.07%. The report also
retains small-map Radix regressions: size-100 retained population costs 2.70%
more and new insertion costs 695 more instructions. Point lookups are unchanged.
Ordinary read-labelled measurements execute update calls; the separately
labelled growth companion includes actual query calls. The fixed Hash partition
probe remains a historical baseline workload, not a current split guarantee.

The [round-eight record](../research/2026-10-17-round8.md) links the four selected
collection changes and rejected growth-hint, automatic object-value and fresh
allocation-admission experiments. No rejected API or Store change is in the
selected product. Final qualification passed 1,253 overlapping native executions
and all 27 freshly built Wasm revisions, including derived wire-record Map
conversion, committed mutation rollback, retry and KEEP.
[Native and existing lifecycle summary](../research/artifacts/2026-10-17-round8/qualification/summary.json),
[collection conversions](../research/artifacts/2026-10-17-round8/new-collection-qualification/qualification.md)
and [targeted lifecycle checks](../research/artifacts/2026-10-17-round8/clear-qualification/qualification.md)
retain separate evidence and limits. The previous
[round-seven comparison](../bench-2026-10-17-114639-comparison.md) records its own
layout, memory and sequence-prefetch tradeoffs against the earlier baseline.

First expanded 13-family absolute baseline:
[17 October 2026, 02:23 UTC](../bench-2026-10-17-022339.md).
The [concise summary](../bench-2026-10-17-022339-summary.md) covers the expanded
13-family baseline: 8,820 verified samples, 2,940 cases and 78 cohorts, run with
24 PocketIC workers. Every three-trial counter and committed-memory result
reproduces exactly. This is an absolute baseline with a new runner/protocol;
it does not claim improvement ratios against the earlier nine-family suite.
The [integration record](../research/2026-10-17-new-collections.md) links the
full instruction/memory evidence, 1,090 native test executions and actual
qualification of 13 existing plus 12 new application Wasms.

Previous nine-family API result: [17 October 2026, 01:40 UTC](../bench-2026-10-17-014045.md).
It contains 6,012 verified samples, 2,004 table rows and 22,050 measured messages
across the full default matrix, run with 24 independent PocketIC workers.
Every three-trial result reproduces exactly. The [matched comparison](../bench-2026-10-17-014045-comparison.md)
records 1,986 improved rows and 18 regressions in both body and inner counters
against the [00:50 baseline](../bench-2026-10-17-005041.md), with unchanged population
memory and 312 additional 100k Map point samples. The selected changes simplify
checked-read code generation and immutable admission entries, and reuse admitted
RTree descendants. RTree gains are substantial; most other gains are small.
The comparison discloses all remaining NodeStore scan and Map/Set reverse-page costs.
The [correctness qualification](../research/artifacts/2026-10-17-round2/qualification/qualification.md)
separately records native/static checks and execution of 13 fresh application and
low-level Wasms.

The [20:52 baseline](../bench-2026-10-16-205256.md) records preserved serial cohorts,
parallel continuation and a separate 184-sample parallel control that matched the
serial measurements.
The [parallel-command qualification](results/2026-10-16-214941/qualification.json)
then ran every collection and placement at size 100 through the normal command;
all 668 samples matched the original serial smoke exactly, including instruction
counts and memory snapshots.

Earlier comparison result: [Collection crate extraction, 16 October 2026, 20:11 UTC](../bench-2026-10-16-201108.md).
All 22 rebuilt candidate Wasms ran through 1,518 measured calls across collections,
populated-Map lookup/insert/search, mixed-field batches and allocation/reuse gates.
No measured instruction regression; all recorded memory snapshots match. The
[crate-split evidence](../research/artifacts/2026-10-16-collection-crate-split/README.md)
distinguishes fresh candidate/control calls from historical baseline evidence.

Previous result: [Store windows, private sequence pools and mixed records,
16 October 2026, 19:30 UTC](../bench-2026-10-16-193017.md). It covers the preceding
optimization pass, matched mo:fast controls and remaining performance gaps.

Earlier focused Map result: [16 October 2026, 18:12 UTC](../bench-2026-10-16-181253.md).
Earlier typed-object implementation: [16 October 2026, 17:38 UTC](../bench-2026-10-16-173800.md).
The [module-fields canister](module-fields/README.md) measures generated private
module fields through two startup-injected services sharing one opaque child.
Its matched baseline/final cohort includes full root scope costs, preserved
neighbors and actual retained/stable backing; it complements collection benches
whose earlier fixtures bound handles directly at startup.

The earlier optimization report uses frozen qualification fixtures:
[mixed records](../research/artifacts/2026-10-16-store-sessions-pools/mixed-record/README.md)
and [expanded allocation/reuse gates](../research/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/mutation-gates/README.md).
They preserve identical app source across baseline/final dependency bindings and
their exact cohort inputs. They are reproduction fixtures, separate from the
canonical benchmark canister crates below. The
[accepted evidence index](../research/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/README.md)
links the complete comparison, source archives and artifact identity proofs.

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
Upstream CDK benchmarks live separately in
[../cdk-rs-bench](../../cdk-rs-bench/README.md), which remains read-only in this
change. Before rebuilding that workspace against the current shared protocol,
its `State` constructors must wrap exact counts in `Some(count)`. No legacy
adapter is retained in RSX. Historical results remain valid, and the default
`bash bench/run.sh` command builds only the 13 RSX families; it does not invoke
the neighboring workspace.

After updating the neighboring protocol consumer described above, the separate
focused Map/control suite can be rebuilt from the repository root:

```sh
bash bench/run-map-control.sh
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
BENCH_SIZES=100 BENCH_TRIALS=1 BENCH_OUT=results/pilot.json bash bench/run-map-control.sh
```

`results/rust.json` contains raw observations and provenance; `summary.csv`,
`memory.csv` and `REPORT.md` contain the current rendered run. The report generator
also preserves a dated results directory and writes a `bench-<UTC datetime>.md`
comparison at the repository root. A failed run remains marked `running` and
cannot be rendered as a completed result. Dated output is immutable: the renderer
refuses to overwrite an existing timestamp; a new run receives a new timestamp.

## Focused Map control workloads and correctness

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
allocation; they must not be added. The retained arena excludes the runtime
prefix; total Wasm capacity includes it. The current prefix is 1026 MiB;
dated reports preserve their recorded artifact geometry. The upstream MemoryManager's
default bucket is 128 Wasm pages (8 MiB), so small maps can fit within an initial
reservation without increasing capacity. A zero delta is not zero memory use.

Live heap bytes, transient peaks, page faults and dirty-page counts are not
available from these counters. Upstream live B-tree allocation is not reported.

Private sequence pools report physical backing separately from logical live
slots. `pool_reserved_bytes` includes free capacity and overlaps
`allocated_block_bytes`; do not add them. `private_slot_bytes` measures aligned
live slot capacity. Earlier baselines lacking these counters report N/A.
Net allocation deltas are not allocation traffic: a zero delta can still include
slot allocation/reuse or offsetting allocation and release.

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
collection service; timed operations use ordinary scoped views. Current services
select collection fields through their own private module memory. The following
focused control scripts preserve the smaller historical workload definitions;
the canonical API suite above covers the expanded interface.

```sh
BENCH_OUT=results/map-before.json bash bench/run-map-control.sh
BENCH_OUT=results/collections-before.json bash bench/run-collections.sh
# After implementing and testing a change:
BENCH_OUT=results/collections-after.json bash bench/run-collections.sh
BENCH_OUT=results/map-after.json bash bench/run-map-control.sh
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

| Collection | Focused control workloads |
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
