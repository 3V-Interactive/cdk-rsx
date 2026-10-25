# IC memory cost model for the next Store optimization

The next useful layout metric is **which regions an operation accesses and
dirties**, alongside bytes copied and Wasm work. One tiny metadata read can cost
more than decoding a whole node. Stable memory has a particularly useful
first-read path, so retained memory is not automatically cheaper.

This is a source investigation and interpretation of the round's measurements.
Candidate screens and the final selected result are distinguished below;
future recommendations remain experiments. The baseline inspected is `acbb2d7`; its
[accepted comparison](../../archive/benchmarks/reports/bench-2026-10-16-234007-comparison.md) records the current
costs. Earlier-format insertion traces are historical material; their enabled
diagnostic collectors require corrected reproduction following the
[collector review](2026-10-17-optimization-review.md#historical-diagnostic-collector-qualification).
The ordinary benchmark results and the independent region probe used below are
unaffected by that diagnostic defect.

## Which IC implementation this describes

Three sources must remain separate:

| Evidence | Identity | What it establishes |
| --- | --- | --- |
| Local read-only IC checkout | `/srv/shared/ic`, `60344996b38c27481445fb45b8f4372cb2673768`, March 2026 | Historical implementation; its tracker configuration is not the current benchmark model |
| Remote IC source inspected on 2026-10-17 | `ef2369f7abab66b2254995e73355002a8130987f` | Current source behavior, not proof of a deployed subnet's configuration |
| Existing benchmark executable | PocketIC 16.0.0, SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792` | Actual measured behavior of the qualified Linux application-subnet fixture |

The PocketIC binary's exact replica source revision was not recovered. The
[same-binary region probe](../../archive/artifacts/2026-10-16-store-implementation/region-probe/README.md)
nevertheless directly establishes the relevant access asymmetry: 378 verified
update calls, three identical trials per case. Current remote source explains
that observation. The earlier [IC execution research](../../archive/background/ic-execution.md) pins a
different October source revision; the mechanisms below were rechecked at the
new revision rather than inferred from the March checkout.

## Four distinct units

| Unit | Meaning for this work |
| --- | --- |
| 64 KiB = 65,536 bytes | Public Wasm/stable memory growth unit |
| 4 KiB on the Linux replica | PageMap and stable bytemap unit |
| 64 KiB in the inspected deterministic tracker | Region mapped and charged on tracked access/write |
| Store arena, buddy block, pool slot or collection node | Our representation; it need not equal an IC unit |

`stable64_read` and `stable64_write` copy exactly the requested ranges between
the two memories. Stable growth provides zero-filled pages and may fail.
Ordinary canister code receives no directly dereferenceable stable pointer; the
replica's internal extra memory is not a public second Wasm memory that an SDK
can simply import. [System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#stable-memory)

The tracker maps a 64-KiB region around an access fault. Its default overhead is
5,000 instructions per constituent OS page: sixteen Linux pages produce
80,000 for first mapped access and another 80,000 for first mapped write. A
first write can incur both. The ignore-modifications mode reports access without
the corresponding dirty charge; query and update experiments must therefore be
distinguished. Mapping is not a promise of a 64-KiB physical disk read.
[Tracker](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/memory_tracker/src/deterministic.rs#L330),
[default overhead](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/config/src/subnet_config.rs#L141),
[OS constants](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/sys/src/lib.rs#L32)

## Stable first reads can avoid source mapping

The replica replaces stable imports with instrumented operations. A native
stable64 read explicitly charges `20 + requested_bytes`, checks ranges, and
counts previously accessed 4-KiB source pages. If **every** source page in the
range is previously unaccessed, it calls `stable_read_first_access`; otherwise
it copies from the injected native stable memory. This explicit charge is not
the complete read cost: generated checks, tracking and destination accesses add
work. [Stable read replacement](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/embedders/src/wasm_utils/system_api_replacements.rs#L589),
[native API overheads](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/embedders/src/wasmtime_embedder/system_api_complexity.rs#L100)

The first-access helper reads slices from `PageMap::Buffer` directly into the
heap destination. It can avoid mapping the native stable source region. A later
read overlapping even one already accessed source page selects the native-copy
path, which may now incur the mapping cost. The destination still independently
needs writable heap memory. [Helper](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/embedders/src/wasmtime_embedder/system_api/stable_memory.rs#L25),
[PageMap slice copying](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/replicated_state/src/page_map.rs#L906)

The existing probe demonstrates this directly:

| Measured update interval | First pass | Second pass |
| --- | ---: | ---: |
| One stable 8-byte read | 310 | 80,310 |
| 64 retained 8-byte reads, 64-KiB stride | 5,122,406 | 2,406 |
| 64 stable 8-byte reads, 64-KiB stride | 4,909 | 5,124,909 |
| 64 stable 8-byte writes, 64-KiB stride | 10,244,141 | 4,141 |

These are whole timed passes, including loop/counter work. The matched
differences establish the charges; dividing totals by region count does not.
"First" means first within that execution, not cold disk or host CPU caches.
The probe pre-touches its tiny destination so that new scratch pages do not
obscure the source effect.

Consequently, a header read followed by a body read in the same stable OS page
can be worse than a single bounded read. Conversely, expanding a read to include
an already accessed neighboring page can lose the first-access path. Packing,
coalescing and caching must be evaluated together.

## What this means for the current Store

The baseline Store already has compact metadata, 32-arena bands, private links,
scope-local authority caching and a 512-byte superblock. Map descendants now
read a compile-sized node directly after admitting the owning resource. These
changes address the earlier repeated-allocation-admission problem; an old
profile's per-layer percentages cannot be assigned to the new source.
[Current Store](../../../ver1/crates/cdk-rsx-store/src/storage.rs),
[current Map](../../../ver1/crates/cdk-rsx-collections/src/map.rs)

The baseline public Map root path is concrete: `NodeId::root` has no extent
tag, so `with_node_bytes` uses `read_bounded_block_with`, admitting the allocation
before reading its payload. This motivated combined checked header/payload reads
at the shared author interface, selected for stable allocations in this round.
The operation must establish bounds and initialized
extent before reading; removing the required public-handle admission is not the
same optimization.

Placement calculations must use physical addresses. Retained Store offset zero
is at **16 MiB + 64 bytes**; stable Store offsets are stable addresses. In this
baseline the first arena data begins at logical offset 25,088, so a logically
aligned pool chunk is not necessarily aligned to an OS or tracker page. For
each nonempty physical range, record `floor(start / 65536)` through
`floor((end - 1) / 65536)`; retain separate stable 4-KiB overlap information.
These are potential footprints, not actual charged-page counts.
[Backing implementation](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs)

These cost mechanisms motivated the experiments below. Later sections record
their outcomes; the table is not an acceptance list.

| Experiment | IC-specific reason | Qualification needed |
| --- | --- | --- |
| One bounded read for adjacent authority and structural bytes | Avoid stable header/body rereads and repeated decoding | Root, Cell, Blob and sequence cases; stale handles and malformed lengths |
| Small collection-private node pools with nearby slot metadata | Fewer remote allocator touches on splits, merges and clearing | Both backings, one insert into committed 100k state, allocation/free churn and retained slack |
| Initialize live ranges once; keep spare capacity untouched until exposed | Reserving bytes is cheaper than explicitly dirtying every reserved region | Safe initialization, recycled bytes, rollback, large-value growth |
| Reuse a bounded scratch window and remove duplicate copying | Fewer transient allocations and repeated source reads | Sparse lookups versus sequential batches, nested immutable reads and complete body counters |
| Keep frequently co-written metadata together | Amortize first-write charge across actual work | Physical region trace; do not shift an equally hot control record into a new region |

These belong in shared Store/backing facilities where their contract is general.
Tree fanout, node slots and packed redistribution belong in Collections. A pool
should not give each small module a dedicated 64-KiB region: many independent
module roots can share one region while preserving ownership.

The stable scratch path currently resizes/zeroes a `Vec<u8>` before copying.
Avoiding redundant zeroing may save instructions, but usually does not eliminate
the destination's first-write charge because the stable copy writes those same
bytes. Backend-specific uninitialized scratch requires a sound
`MaybeUninit`/raw-copy contract; creating a byte slice over uninitialized storage
would not be a valid shortcut.

Fresh retained growth already avoids clearing newly grown physical pages; it
only clears previously allocated tail capacity. Stable growth relies on the IC's
zero-fill contract. However, ordinary Store allocations initialize their entire
declared accessible payload. For larger local arenas, keep the distinction
between reserved backing capacity and initialized slots explicit. Existing pool
backing already demonstrates this narrower initialization contract.

## Wasm64, copying, execution and limits

The inspected instruction schedule charges scalar and SIMD loads/stores 2 in
Wasm64 mode. Bulk `memory.copy`/`memory.fill` have static overhead plus a dynamic
length charge. Prefer inspecting emitted Wasm and measuring packed/bulk code to
assuming native Rust CPU performance predicts IC instructions. This is an
optimization within our wasm64-only target, not a reason to restore wasm32.
[Instruction metering](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/embedders/src/wasm_utils/instrumentation.rs#L358)

The current public limits are 6 GiB Wasm64 heap and 500 GiB stable capacity.
Ordinary replicated executions may access/write 2 GiB of stable memory; upgrades
8 GiB; queries 1 GiB. Capacity, access limits and instruction budgets are separate.
Current documented instruction ceilings are 40 billion per update and
300 billion per install/upgrade. Do not infer that a large stable allocation can
be traversed in one call. [Resource limits](https://docs.internetcomputer.org/references/resource-limits/)

The IC supplies execution rollback. DTS pauses the execution rather than
committing intermediate Store state; a later trap can discard earlier slices.
This gives no reason to reintroduce an undo journal. Ordinary update execution
can be time-sliced subject to the runtime's limits; collection methods still
need bounded work where callers require a predictable operation budget. A single
enormous copy cannot automatically be divided into smaller operations by DTS.
[Message execution properties](https://docs.internetcomputer.org/references/message-execution-properties/),
[slice-overrun behavior](https://docs.internetcomputer.org/references/execution-errors/#slice-overrun),
[our upgrade investigation](../../archive/background/ic-atomic-upgrade-execution.md)

## How to judge a candidate

Use the accepted 234007 suite as the baseline and an identical pinned PocketIC
binary. Restore committed state before single-operation probes; same-call
construction deliberately warms memory and is a separate workload. Keep update
and query results separate. The current API bench's read cases use an immutable
Store scope inside the replicated `api_measure` update endpoint; they are not
non-replicated IC query measurements. Record complete method-body and inner-operation
counters, physical requested ranges, copied bytes and committed memory metrics.

An ordered backend trace alone misses direct heap/stack accesses, SDK accesses
before the trace, and retained bytes read inside lending callbacks. A lending
interval includes its callback. A region's first visible backend event therefore
does not prove the event paid its first-access charge. Do not label modeled
footprints as replica dirty-page counters or sum nested spans. Paired
uninstrumented artifacts decide performance; profiled intervals explain it.

The largest immediate shared-layer opportunities are fewer independent region
touches and fewer repeated source reads, not a global scan or a compulsory
64-KiB cache. Small narrow writes remain valuable even when a first-write charge
dominates: they avoid copying unrelated bytes and keep sparse operations within
their intended working set.

## Candidate observations during this round

The [standalone allocator-handoff screen](../../archive/benchmarks/results/2026-10-17-allocator-handoff/comparison/instructions.csv)
contains 548 compared rows: 80 improve, 462 are unchanged and six constructors
increase by exactly 128 instructions. Candidate screening uses one trial against
the three-trial accepted baseline; this is not final qualification. The largest
percentage improvement is about 0.41%. Body and inner deltas agree in every row,
so this candidate does not shift work across those counter boundaries. The
10,000-entry Map's single hit, new insertion and hit removal are unchanged in
both backings; population accumulates smaller allocation savings. These results
support a modest allocator-work reduction, not a demonstrated elimination of an
80,000-instruction region charge. A reduction in backend calls alone would not
establish the latter.

The [cached SDK Store screen](../../archive/benchmarks/results/2026-10-17-cached-store/comparison/instructions.csv)
improves all 758 compared rows, again with one candidate trial. Every inner
operation interval is unchanged. For single-message reads the body saves 3,994
instructions retained and 4,102 stable; writes save 7,310 and 7,418 respectively.
The stable 100k Deque batch read falls from 922,094 to 917,992. This is measured
scope overhead reduction, not evidence of removing an 80,000-instruction charge
or a measurement of the complete IC message including transport.

Two considerations guide trace interpretation:

- **Cached SDK Store:** removing an early open/anchor read may move a region's
  first-access charge into the first collection operation. Inner instructions
  could rise while complete body instructions fall; that did not occur in this
  screen. Stable read-path changes make a simple fixed subtraction insufficient.
  Follow all 4-KiB pages inside the tracking region: avoiding one repeated page
  read may merely move mapping to a later repeated read elsewhere in the same
  64-KiB region.
- **Fused bounded reads:** compact Map roots request the maximum supported node
  extent, larger than their actual payload. Stable read-ahead may cross adjacent
  4-KiB pages and copy extra bytes, while retained lending touches only the bytes
  its callback reads. Include small maps and multiple probe positions, and do
  not treat the lent range as a count of actual retained page faults.

Cache lifecycle qualification must retain query discard, atomic rollback,
snapshot restoration and startup reset. Retaining a Store object across calls
does not retain an IC first-access credit: each execution still has its own
tracking history.

### Corrected current-source profile

Use only [profile V2](../../archive/artifacts/2026-10-17-current-profile-v2/results.json) and
its [ordered events](../../archive/artifacts/2026-10-17-current-profile-v2/analysis/ordered-events.csv).
Its 144 samples pass, with three repetitions. The earlier checkpoint had a Rust
aliasing defect in diagnostic post-timing serialization and is rejected evidence.
After fixing the collector, all keyed ordered events and all timed body/inner
intervals reproduce exactly; CSV case order differs because workers complete
independently. These remain instrumented intervals, not production timings.

The 100k stable Deque batch lookup has nine backend reads near 81,000
instructions: one bitmap byte and eight eight-byte reads. Every expensive read
overlaps a previously read 4-KiB source page. For example, the eight bytes at
189,448 cost 1,006 on event 27 and 81,006 on event 32. The later access maps its
region despite that region already appearing in the requested-byte footprint.
Counting distinct requested regions would miss this change of replica path.

The same trace explains why removing the SDK open cannot be credited with a
free 80,000 instructions. Open first reads stable bytes 0–143; the later bitmap
read at 512 maps region zero. But subsequent module-header/payload reads at
25,600/25,664 overlap another 4-KiB page inside that same 64-KiB region, and the
sequence header at 25,152 is read repeatedly. Avoiding the early bitmap mapping
still leaves later accesses capable of mapping the region. This is a
source-backed explanation consistent with the cached candidate's unchanged
inner counters; a cached-candidate ordered trace has not separately isolated
which later access acquires that charge.

For the empty scopes, the raw retained-anchor read is outside backend hooks.
Its address lies in the same first retained tracking region as subsequent Store
metadata. The approximately 81.6k exclusive `EndpointBody` phase is
consistent with that early 80k access charge, but does not independently
attribute every instruction to it. Removing the early anchor does not remove
the region's later required metadata access.

### Freeing a node touches remote list metadata

For NodeStore removal from 100k entries, these four `StoreFree` writes are the
first observed accesses to their respective physical tracking regions:

| Event | Stable offset | Stable / retained physical region | Bytes | Gross stable / retained instructions | Source-order role |
| --- | ---: | --- | ---: | --- | --- |
| 71 | 1,101,876 | 16 / 272 | 1 | 160,999 / 161,078 | Buddy-state byte |
| 75 | 10,228,768 | 156 / 412 | 8 | 161,006 / 161,085 | Previous link in the existing free-list head |
| 107 | 10,350,112 | 157 / 413 | 8 | 161,006 / 161,085 | Previous link in another free-list head |
| 130 | 5,317,152 | 81 / 337 | 8 | 161,006 / 161,085 | Next live allocation's previous membership link |

Retained physical addresses equal the stable offsets plus 16 MiB + 64 in this
matched fixture. Each interval is exactly 160,000 above a warm same-width write
in the same trace. Together with the independently qualified region probe,
this strongly supports first mapped access plus first-write charging. It is not
a count obtained from an exposed replica dirty-page counter.

The roles follow unique source operation order and address formulas, checked
independently by the allocator investigator; the trace does not record stored
pointer values. The freed payload slab is at 5,286,912, order 1; its buddy
address computes to 1,101,876. The next freed leaf is at 5,381,632, order 2.
After writing their free headers, `free_push_in` updates old free heads at
10,228,736 + 32 and 10,350,080 + 32. Freeing the branch at 5,444,096, order 4,
updates its live-list neighbors, including 5,317,120 + 32. The three freed
headers themselves cost only 1,062 stable / 1,141 retained each.
[Allocator paths](../../../ver1/crates/cdk-rsx-store/src/storage.rs)

Thus the extra work is largely remote allocator bookkeeping in this path,
not copying the freed payloads. Small node pools can amortize ordinary free-list
and membership updates across slots, while packed branches reduce different
work. Pool controls can introduce their own remote writes, and the current
right-leaf candidate leaves branches and values as ordinary allocations. These
facts justify testing the pool; they do not predict its net instruction saving.

### Pooled leaves: less capacity, uneven instruction costs

The [pool point screen](../../archive/artifacts/2026-10-17-performance-candidates/pooled-leaves/points-comparison.csv)
has three trials per case. Its retained median single-insert and hit improve,
but appending 32 entries regresses 26.4% retained and 21.5% stable despite
allocating fewer blocks. Insertion at rank 93,749 adds exactly 160,106
instructions in both backings with **no allocation during the operation**.
Retained hits at ranks 12,499 and 99,999 add 80,074; corresponding misses add
only 74, as do the stable hits and misses. These controls point toward changed
physical access placement rather than substantial extra routing work. Without
an ordered candidate trace, they do not identify the particular newly charged
region or prove a stable first-read fallback caused any individual regression.

The [18-cohort API screen](../../archive/benchmarks/results/2026-10-17-pooled-leaves/comparison/instructions.csv)
contains 392 improvements, 688 regressions and 18 unchanged cases. This broader
screen has only one candidate trial. A 100k Map reduces allocated bytes from
7,108,864 to 6,193,664 and total IC capacity by 1 MiB, but common point operations
also regress materially. Deferring this pool geometry is warranted: fewer
blocks and denser packing do not by themselves improve IC execution. Any later
geometry experiment should retain successful-hit versus missing-key controls,
nonallocating insertions, neighboring/scattered batches and committed memory
measurements together.

### Fused admission favors sparse stable reads

The first [fusion screen](../../archive/benchmarks/results/2026-10-17-fused-read/comparison/instructions.csv)
has 846 API cases, with one candidate trial. Stable 100k Map point medians
improve by roughly 78k instructions for hits and 79k for insertion in the
separate three-trial point screen. Stable RTree window searches improve
37–39%, while its paged full traversal regresses about 5–6%; retained full
traversal also regresses about 4–5%. These are whole-body comparisons.

The sparse gains are consistent with removing a separate header read that
promotes the payload access onto the mapped path. An ordered candidate trace
has not isolated the exact charged sites. RTree nodes are exactly 400 bytes
and request equal minimum and maximum lengths: the old path reads 64 + 400
bytes, and the fused path reads 464. Its full-traversal regression therefore
cannot be explained as oversized payload read-ahead. Longer traversals amortize
mapping costs while exposing the new helper/control-flow work; exact attribution
among those costs remains unmeasured. Retained memory has no stable first-read
shortcut, so selecting fusion only for stable allocations is a justified next
screen. Such selection would not itself fix the stable full-traversal tradeoff.

### Deriving a sequence endpoint removes a separate write obligation

The [sequence-header screen](../../archive/benchmarks/results/2026-10-17-sequence-header/comparison/instructions.csv)
has 492 improved and 96 unchanged cases, with one candidate trial. At 100k
entries, stable Deque single back-push saves 80,426 instructions and back-pop
saves 80,246; retained saves 519 and 339. The change derives the tail endpoint
from the first slot and public length, removing the ordinary tail-only header
write. In the corrected baseline append trace, that header write costs 81,006
and first dirties stable region zero, independently of the tail chunk and the
retained resource descriptor. The matched source change and measured delta
strongly support removing this separate dirty-region cost. They are not an
exposed replica page-counter measurement.

Full-ring overwrite still changes the stored first slot and therefore retains
the header write; its single-operation saving is only 102 in either backing.
Likewise a batch that eventually changes chunk links must still publish a
header. This demonstrates why one removed tiny write can help a single call
much more than its byte count suggests, without promising an 80k saving on
every tail operation or chunk boundary.

### Combined qualification

The selected combination uses fusion only for stable addresses and retains the
original retained admission path. Its [100k Map point comparison](../../archive/artifacts/2026-10-17-optimized-store/points-comparison.csv)
improves all 104 cases, with 312 samples and exact three-trial repetition.
Retained median hit/insert move from 395,563 / 667,714 to 388,999 / 657,306;
stable medians move from 288,970.5 / 717,382 to 202,454.5 / 626,980. Stable hit
and missing-key medians both save 86,516 instructions. That includes several
shared changes; it must not all be labeled a mapping-charge saving. Neighboring,
scattered and append batches also improve in both backings.

The selected [005041 full matrix](../../archive/artifacts/2026-10-17-optimized-store/comparison/api-comparison.csv)
improves 1,948 of 2,004 body rows; 45 RTree and 11 NodeStore rows regress.
At 100k, RTree paged full traversals with ordinary page budgets regress
4.65–5.91% retained and 8.23–8.56% stable. Their extra work is overwhelmingly
inside the operation interval. Retained's original admission fallback therefore
does not establish unchanged performance for its enclosing compiled path.
Every Map, Set, Deque, AppendLog, HistoryRing, Cell and Blob body row improves.
The [benchmark report](../../archive/benchmarks/reports/bench-2026-10-17-005041.md) records the three-trial full suite
and the remaining RTree traversal tradeoff; Actor revision reuse remains in the
selected implementation.

Actor admission runs before the inner timer, but it also changes cache priming:
the old catalog load calls `read_block`, whereas revision reuse omits it. The
allocation cache keeps its first entry separately and preferentially evicts
from the remaining tree, so removing this early admission can affect later
cache state and transient allocation behavior. Compiler control-flow/inlining
changes are another possibility. Fusion also splits ordinary `raw_block`
admission into `live_arena` and `decode_block`; retained fallback still uses
those changed helpers. Neither mechanism is isolated by the current timings;
the regression should not be assigned to stable mapping when it also appears
on the retained fallback.

These full RTree page-loop cases record one canister message. They repeatedly
call the paged collection API within one update, sharing Store caches and IC
access history across pages. They are valid warm traversal workloads, but do
not measure an application resuming one page per canister call, which would
start a new execution and tracking history each time.

The [no-Actor comparison](../../archive/benchmarks/results/2026-10-17-no-actor/comparison/instructions.csv)
reverses only revision reuse against 005041. Its one-trial, 106-row screen has
32 improvements and 74 regressions with unchanged committed memory. RTree full
paged traversal improves only 0.6–2.8%, leaving substantial regression against
the original baseline; sparse point misses worsen about 2.1%. This establishes
that Actor reuse contributes to the measured tradeoff, not that it explains the
whole regression or that a particular cache mechanism is proven. The candidate
was rejected and the selected Actor implementation restored.

The strongest source-backed next allocator target is remote list maintenance:
the corrected removal trace identifies the actual free-head and live-membership
links that acquire new dirty regions. Arena-local free/membership indexing is a
future experiment, not an accepted design. It targets a shared cost across
collections without relying on the rejected leaf-packing geometry. Exact-size
RTree admission also deserves investigation because its exact-size full
traversal regression cannot be explained by oversized payload reads. Next work
should isolate that shared admission/cache/code-generation path, then target
the traced remote allocator writes. No further layout or cache implementation
is accepted on the strength of these hypotheses alone.

### Follow-up baseline

The selected implementation is committed as
`d8635bfe951e98561d0b25703155a030d6e7054d`; run 005041 is the baseline for the
next optimization round. The corrected ordered profiler above still measures
`acbb2d7`. Its addresses and phase percentages must not be relabeled as current:
packed rebalancing, batched clear, derived sequence endpoints, Actor admission
and stable fusion can change which operation acquires a region charge.
New admission/cache and allocator candidates require measurements against
005041, with fresh traces if exact current attribution is needed. The first
source target is ordinary RTree admission on both backings; stable-only policy
does not isolate the retained helper code from compiler effects.

A side table for allocator backward links must remain outside ordinary payload
admission: most readers need ownership, bounds and incarnation, not free/live
list links. Making every checked read fetch an extra metadata region could
trade allocator savings for sparse-read regressions. A dense side table costs
32 KiB per 1-MiB arena at eight bytes per 256-byte granule; smaller indices need
an explicit address bound. Its placement must reduce distinct write regions,
not merely move a 160k cold write from a payload header into a new cold table.
Preserve the packed live-start band and exploit zero-filled growth rather than
eagerly touching the entire reserved table. For example, inserting 32 KiB before
the first arena would move the initial descriptor allocation from logical
41,472 to 74,240, outside its current hot tracking region. A cheaper free-list
update could then impose a new region access on ordinary sparse operations.
These are experiment constraints, not a selected allocator layout.

For Sequence lookup experiments, retaining ancestor addresses alone still
requires repeated reads of different child entries in the same stable OS page.
Bounded, lazy 256-byte radix-node windows can instead read that initialized
node once and reuse its entries. This may preserve the first-read path, at the
cost of extra bytes on isolated lookups. Windows must follow the collection's
revision and scope; out-of-range misses should retain their early return.
Single lookups and physical page-boundary cases remain necessary controls.

The [Sequence window screen](../../archive/artifacts/2026-10-17-round2/sequence-windows/report.md)
rejects that particular implementation: only 24 of 588 body rows improve and
564 regress, with unchanged committed memory. At 100k, Deque batch-32 lookup
improves 22.6% stable and 3.9% retained, but a single lookup costs about 1.1%
more in both backings and even simple endpoints acquire extra work. The batch
benefit is real; carrying these caches on the ordinary scoped view does not
earn its general cost. The screen does not isolate how much comes from changed
mapping history, fewer metadata reads, extra copies or view initialization.

The [two-helper inlining screen](../../archive/artifacts/2026-10-17-round2/read-codegen/report.md)
is a first measured separation of these costs: 396 of 470 body rows improve,
74 remain unchanged, and none regress in the one-trial API subset. RTree 100k
full page loops improve roughly 0.36–0.76% retained and 0.75–1.62% stable;
committed memory comparisons are unchanged. The three-trial Map point medians
save 174 instructions retained and 304 stable. This is a modest measured
instruction-shape improvement, not evidence of eliminating an 80k tracking
charge or explaining the entire earlier RTree regression. Combined qualification
is recorded below.

The independent [scalar-helper inlining screen](../../archive/artifacts/2026-10-17-round2/scalar-inline/report.md)
improves all 470 measured body rows, with unchanged committed memory. Its
three-trial Map point matrix saves 304 instructions on median single inserts,
hits and misses in both backings. These small, matching backing deltas fit
reduced submitted instruction work, not a new physical-region saving. The
actual Wasm removes all 25 `get64` calls while retaining variable-index bounds
checks; full 100k RTree page loops save exactly 5,657,828 instructions across
tested budgets and both backings. The
[compact Read admission cache](../../archive/artifacts/2026-10-17-round2/compact-read/report.md)
stores admitted length and flags instead of the full allocator block record;
its standalone screen has 505 improved, 77 regressed and 310 unchanged body
rows. Map point reads improve, while inserts are unchanged. Neither experiment
should be credited with the other's standalone gain; their selected combination
is measured below.

The [four-inline-entry cache screen](../../archive/artifacts/2026-10-17-round2/inline-four/report.md)
is a useful counterexample: 801 of 892 inner rows improve, but 657 body rows
regress once scope setup and teardown are included. Median single Map reads
save 620 instructions inside retained operations and 371 stable, yet body
cost rises 5,629 / 6,143. Increasing an inline cache can avoid tree work while
making the surrounding access object more expensive. Native `size_of` growth
alone does not identify the emitted Wasm copies, initialization or extra heap
regions; the measured body cost decides whether this optimization is useful.
This four-entry implementation was rejected.

The [RTree descendant-access screen](../../archive/artifacts/2026-10-17-round2/rtree-access/report.md)
shows a much larger change with unchanged committed memory and node placement.
For 100k full traversal with result pages of 256, retained saves 347,023,834
instructions and stable saves 349,711,360 (about 75% and 71%). Similar absolute
savings in both backings support removing repeated shared admission/cache work,
rather than attributing the entire gain to stable page mapping. Sparse windows
also improve about 9.6% retained and 13.4% stable. The one-trial screen has 101
improved rows and 31 small regressions, at most 328 instructions. Checked roots
and decoded cursor frames remain authority boundaries; reached descendants use
the existing private author interface. The fresh baseline phase counts below
support the admission diagnosis; the selected combination is qualified separately.

The separate [Wasm/runtime investigation](2026-10-17-round2-wasm-runtime.md)
pins the replica's compiler configuration and submitted instruction weights.
Both inspected IC source revisions select Cranelift `OptLevel::None`; the
October source uses Wasmtime 48.0.1 and the local March checkout 42.0.1. These
are not an identification of the PocketIC binary's replica revision. Improving
submitted Wasm can reduce metered operations; faster native scheduling alone
does not remove the already assigned Wasm charges.

### Fresh second-round attribution

The [new profile](2026-10-17-round2-store-profiling.md) directly measures
`d8635bf`; it does not transfer old phase shares onto the new baseline. The
100k RTree result-256 full walk performs 38,922 node loads and 37,972 allocation
cache misses, with 37,844 evictions. That supports repeated admission as a
concrete shared cost. Instrumentation substantially perturbs timings, so these
operation counts are stronger evidence than treating its gross phase shares as
ordinary execution percentages.

The four small allocator writes listed earlier reappear at the same logical
addresses in the fresh single-remove trace. Each again has no earlier observed
range in its physical tracking region and exactly 160,000 excess instructions
over a warm same-width write. The stable live-bit write at 2,957 instead costs
80,999: an earlier overlapping header/payload read had already mapped region
zero. The stripe candidate's formulas place the four targeted writes in stable
regions 20/25/25/20, or retained physical regions 276/281/281/276. This validates
the proposed grouping arithmetic; additional candidate accesses and whole-call
results still determine the net gain.

The [allocator stripe screen](../../archive/artifacts/2026-10-17-round2/allocator-stripes/report.md)
then saves 317,350 instructions on retained NodeStore 100k single-remove and
317,854 stable: close to two avoided 160k cold-region costs, with additional
bookkeeping. That is consistent with the grouping prediction, not an exact
candidate trace attribution. The broader result argues against this geometry:
10k single insertion adds 161,289 / 161,205 instructions, 100k removal batches
regress about 1.9%, and Map 100k total committed capacity rises 1.5 MiB while
allocated payload bytes stay unchanged. Most sparse reads improve only two
instructions. Moving allocator links can help one cold path while introducing
a new cold region on another; a single successful removal does not establish
a shared allocator improvement. This stripe layout was rejected.

Deque's nine expensive stable reads also remain. The first is now the module
payload at 25,664 after its header at 25,600; the other eight overlap earlier
8-byte accesses in their respective 4-KiB pages. The moved first charged site
illustrates why removing an early startup read need not eliminate a tracking
charge. An owned radix window can change this history, but it must not be
credited with eliminating all nine charges before its ordinary screen.

### Accepted second-round combination

Run [014045](../../archive/benchmarks/reports/bench-2026-10-17-014045.md) qualifies four changes together:
ordinary-admission helper inlining, scalar `get64` inlining, compact immutable
admission facts, and RTree private descendant access. It retains format 9 and
the existing allocator geometry. The larger inline cache, Sequence windows and
allocator stripes are excluded. New collection implementations are a separate
qualification and are not inputs to this result.

The [full comparison](../../archive/artifacts/2026-10-17-round2/combined/comparison/api-comparison.csv)
has 2,004 cases and 6,012 samples: 1,986 body rows improve, 18 regress, and all
instruction intervals repeat exactly across three trials. Every RTree row
improves. At 100k, its full paged traversal improves 43.6–74.1% retained and
41.2–71.5% stable across the recorded budgets; population improves 40.1% and
39.2%. The large gains on both backings support removing shared admission/cache
work, rather than an explanation based only on stable first-read promotion.
All [972 population memory comparisons](../../archive/artifacts/2026-10-17-round2/combined/comparison/population-memory-comparison.csv)
are unchanged; these are committed counters and capacities, not transient peaks
or replica dirty-page counts.

All [104 Map point cases](../../archive/artifacts/2026-10-17-round2/combined/points-comparison.csv)
improve. Retained median hit/insert move from 388,999 / 657,306 to
387,820 / 656,804; stable medians move from 202,454.5 / 626,980 to
200,896.5 / 626,361. These are modest additional shared-path gains on the
already optimized baseline, not another 80k sparse-read improvement.

The 18 regressions are nine Map reverse-access rows, six retained NodeStore
scan rows and three Set reverse-access rows. The largest percentage is a
retained NodeStore prefix scan at +1.91%; its 100k full paged scan is +0.71%.
The compact-cache standalone also has that full-scan regression, but this does
not isolate an exact code-generation or transient-allocation cause. RTree's
retained result-256 traversal costs about 4.0 million more instructions in the
combination than with the descendant-only candidate, while the stable
counterpart saves about 76,000 more.
Standalone gains must therefore not be added together or all assigned to one
mechanism. The accepted outcome repairs the prior substantial RTree regression
and preserves the shared Store interface without an allocator format change.

### New collection designs under the same IC model

The new HashMap/HashSet, compressed RadixMap and blocked BloomFilter designs
should use the same admitted private-descendant interface. None needs a new
Store framework or a local transaction protocol.

| Design | Target-specific choice to measure | Essential controls |
| --- | --- | --- |
| Hash directory and buckets | One bounded node read per level; compare full hashes before loading keys, and keep values separate | Cold hit/miss, local split, shared hash prefixes, exact-hash chains, neighboring/scattered batches |
| Compressed radix nodes | Inline short prefixes; tag compile-known node extents; fetch overflow prefixes only when needed | Fanout transitions, long shared prefixes, cold points, warm traversal and physical page boundaries |
| Blocked Bloom filter | Read one small bit block once and apply all masks locally; publish changed lanes/ranges together | Repeated versus scattered block probes, occupancy/false positives, insertion, logical clear and physical retirement |

Private node bounds must describe initialized bytes. A dense 2,112-byte radix
node may span stable OS pages and copies its requested extent, while retained
lending may touch only the header and selected child. Sparse hashing can trade
more dependent reads for bounded local splits; no fanout is automatically
optimal under both backings. Persistent hashing/seed identity must remain
defined across upgrades rather than depend on a transient default hasher.

Epoch-based Bloom clearing changes logical membership while retaining backing
capacity; it is different from reclaiming that storage. A later insertion can
still incur a cold stable write even when logical clear only updated retained
metadata. These are candidate design implications, not measured collection
performance results.
