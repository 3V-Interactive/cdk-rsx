# Shared collection performance investigation — 16 October 2026

The task is to measure the current Store on the IC, broaden coverage beyond Map,
and remove common costs at their owning layer. Read-only reviewers independently
examined Store caches, codecs/scoped access, collection implementations and the
benchmark methodology. Neighboring repositories were not modified.

## Findings from implementation review

1. Before this change, every buddy-tree state byte cleared the write scope's checked-block
   cache. Splitting free space cannot change a disjoint live allocation. Allocation
   therefore discards established facts unnecessarily. Release/reuse, descriptor
   retirement and control-block flag changes still require explicit handling.
2. Several original write paths bypassed their own coherent descriptor cache. Metadata writes
   already update it; reloading descriptors from backing memory adds work without
   establishing a new invariant.
3. `Memory::with_bytes` and `StoreRead::with_block_bytes` already provide checked
   lending for retained memory, but Cell, Map payload and sequence reads first
   allocate a temporary byte Vec. Decode can consume a borrowed slice and return
   an owned value. Stable memory still needs a copy buffer; this is an arena
   property, not a separate collection implementation.
4. `Cell::set` reads and decodes the previous value only to discover old persistent
   edges. A codec whose static reference depth is zero cannot contain those edges.
   The old decode can be omitted for that contract; edit still decodes its snapshot.
5. Inline sequence slots are bounded to 72 bytes including framing. A fixed stack
   buffer can replace the write-side Vec without changing stored representation.
   Deque, Queue, HistoryRing and AppendLog share that layer.
6. Scoped service access is already a small borrow around these operations. A
   module's record selection can add a Cell decode; collection benchmarks binding
   known identities once do not measure that application-specific lookup cost.

## Measurement decisions

Separate canister crates now exercise Set, Deque, HistoryRing, AppendLog,
NodeStore, RTree, Cell and Blob, each in retained and stable placement. Map keeps
its existing matched upstream comparison. All measured operations use scoped
service views, with declarative roots and operations in the collection service.
Queue is Deque's alias and does not need a duplicate implementation benchmark.

The collection cohort uses 100, 10,000 and 100,000 entries, or payload bytes for
Cell/Blob, with three fresh trials. Every build validates its complete contents;
point tests restore the same populated snapshot and validate returned data,
mutations and final length. NodeStore inputs use the actual returned opaque IDs;
there is no auxiliary lookup map. Placement of all constituent resources is
checked at installation, outside timing.

Review corrected Cell growth/shrink from 32 equal sets to one operation per
snapshot: otherwise 31 ordinary replacements would conceal the growth cost.
Blob prefix and range labels state their bounded extent. RTree currently tests
unique grid points, not overlapping windows. Blob sizes here do not reach a
multi-level radix index. Set/RTree use shuffled dense keys; Map retains its
unsigned-half trace. Compare before/after within a trace, not across different
structures as if they had equal semantics.

Both instruction counters use performance_counter(0). Body includes scoped
access and finalization; loop isolates the operation loop. Neither includes
Candid decoding/reply nor total IC accounting. Collection output allocations and
NodeId encoding are included; Cell replacement input buffers are prepared before
timing. Those buffers can increase Wasm capacity. Report Store allocated bytes
separately from Wasm/stable capacities; neither is a measurement of live heap,
page faults, dirty pages or peak replica memory.

Source, Wasm, harness and PocketIC hashes accompany every completed run. Sources
remain unchanged between fingerprinting, building and completing each cohort.
Archived mo:fast numbers remain historical context, not a matched IC run.

## Follow-up opportunities

After shared changes, inspect bounded node traversal/decoding, initialized
allocation without duplicate zeroing, sequence metadata reuse, Blob radix pointer
reads, and NodeStore edit's Map get/put traversal. Each needs its own correctness
argument and matched experiment. Avoid collection-private copies of allocator
policy, caches, journaling or unchecked fast paths. Any initialized allocation
primitive must preserve zeroed slack and stale-data isolation.

Implementation, qualification and measured changes are recorded below.

## Collection-level findings during the baseline

AppendLog and HistoryRing each publish length/header state through the shared
sequence push, then reload metadata and publish the next absolute position in a
second update. A private next-position argument can fold that update into the
existing publication. Ring must still reload current metadata inside push after
any eviction; carrying its earlier length forward would be incorrect. Cursor
revisions need to change, not retain a particular count of internal increments.

RTree's area-only tie-breaking degenerates on collinear points and lines. A
separate native probe checks six 10,000-item geometries against brute-force
intersection results after reopening, recording node visits for 32 probes. Before
changing the policy, horizontal and vertical datasets each loaded 120,928 nodes
in total; the narrow grid loaded 12,098, square grid 824, scattered points 595,
and overlapping boxes 993. These are logical node loads including continuation
reloads, not IC instructions or physical page faults. The probe's purpose is to
qualify a geometric tie-break across shapes rather than tune only the IC grid.

The proposed spatial change retains area enlargement and area as primary scores,
then uses exact half-perimeter enlargement/margin for ties. Quadratic seed choice
uses signed margin waste only after equal signed area waste; PickNext similarly
uses margin enlargement difference only after equal area difference. i128/u128
arithmetic covers the entire i64 coordinate domain. This policy belongs to RTree,
while allocation, identity validation and byte lending remain shared Store work.

The first full attempt stopped at Cell growth because a 200-KiB replacement
exceeded the SDK's 128-KiB argument envelope. The corrected harness generates
owned Cell input from bounded size/seed arguments before timing and verifies the
whole grown value inside an untimed query. It does not enlarge the SDK envelope
or transmit a too-large verification reply. The corrected large smoke run passed;
the full cohort was rerun and completed rather than treating partial results as complete.

## Implementation and intermediate qualification

The first implemented pass added checked owned-result decoding in Store
infrastructure, routed Cell/Map/sequence payload reads through it, used static
zero reference depth to skip Cell replacement's old-value decode, retained live
allocation facts across unrelated allocations, and reused the write descriptor
cache. Inline sequence writes use stack storage; Log/Ring share one final push
metadata publication. RTree uses the reviewed exact margin tie-breaks. Thin
scoped adapters now cover the benchmarked collection APIs without raw access.

Native counting/locality wrappers now forward the slice API while counting its
logical ranges; otherwise instrumentation would silently force the slower copy
path. Logical read volume must not be renamed copy volume.

The first matched IC pass showed gains for Cell reads/replacement, NodeStore
construction, Log/Ring append and Blob range reads. It also exposed a 1–2% Map
build regression despite improved queries. This prompted a second shared-layer
change: private descriptor projections avoid cloning all 224 bytes for one field;
operations with a freshly validated descriptor avoid immediately checking it
again; payload writes update only the cached revision after both persisted writes
succeed, without removing and reinserting the BTree cache entry. No mutation or
callback can intervene in that short validated path. General write-scope cache
hits still check changing descriptor state.

A one-trial 100,000-entry IC diagnostic of projections brought Map building below
the original baseline in both placements. That diagnostic is provisional; the
final full matched cohort below is the reportable result.

Tests cover both storage placements, allocation/group allocation without
invalidating a disjoint live block, same-offset reuse with a fresh incarnation,
retirement/descriptor reuse, warmed allocator-control rejection, copied/borrowed
decoding, owned snapshots after mutation/reopen, malformed bytes, bounds,
zero-length values, static-leaf replacement versus edit, Ring cursor invalidation
on insertion and eviction, metadata preservation across successive payload writes,
full-range geometry arithmetic and collinear locality under tiny cursor budgets.
A compile-fail doctest proves that decoded block slices cannot escape.

The native six-geometry probe's post-policy total node loads were 309 for each
collinear dataset, 765 for the narrow grid, 709 for the square grid, and unchanged
595/993 for scattered points/overlapping boxes. Every result still matched brute
force. These results qualify traversal shape, not IC cost on those extra shapes.

## Final matched results

The [dated report](../../archive/benchmarks/reports/bench-2026-10-16-154217.md) archives the complete original
baseline and final runs: 846 collection observations and 336 Map/control
observations on each side, three trials per case. It validates matching workload,
units, trial IDs, compiler and PocketIC binary, and reports median body/loop
instructions plus populated memory. Immutable raw runs include provenance hashes;
native geometry CSVs lack the IC runner's per-run provenance record and are
identified separately. Intermediate passes are retained as diagnostics, not the
final comparison.

At 100,000 entries (100,000 payload bytes for Cell), selected reductions in body
instructions per unit are:

| Operation | Retained reduction | Stable reduction |
|---|---:|---:|
| Map construction | 7.9% | 7.4% |
| Map new insert | 8.7% | 8.2% |
| Set construction | 5.9% | 5.2% |
| Deque construction | 41.6% | 38.8% |
| AppendLog construction | 55.4% | 52.5% |
| HistoryRing overwrite | 40.8% | 36.6% |
| NodeStore construction | 48.4% | 48.5% |
| RTree point hit | 46.0% | 45.7% |
| Cell read | 62.1% | 0.2% |
| Cell replacement | 58.1% | 58.1% |
| Blob 256-byte range read | 15.5% | 14.2% |

All matched Map traces improved, although its single-hit improvement at 100,000
entries was only 0.6% retained / 0.5% stable. The original upstream controls'
instruction counts were identical between runs. RSX construction still costs
about 3.8–3.9 times the raw upstream stable-structures stack in this 100,000-entry
trace. These changes do not achieve superiority over upstream or archived
mo:fast; the latter is not a matched environment/workload comparison.

There is a material spatial tradeoff: the 100,000-entry RTree miss cost increased
from 31,631 to 58,008 instructions retained, and 31,326 to 57,348 stable, about
83% in each case. Loads rise from 3 to 6.1875 nodes per probe. The 32 absent keys
map to `(672..703, 97)`, beside the partially filled final grid row but inside
the tree's overall rectangle `[0,1023] × [0,97]`. Changed grouping prunes that
particular gap later. Successful point searches and removals improve substantially;
at 10,000 entries, hit cost drops about 95%. Retaining the policy is justified by
its broader geometric improvements and correction of collinear degeneration,
not by a claim that every spatial query improves. Further policy work must
include several miss geometries.

Of 282 other-collection workload configurations, 35 regress: those two RTree
cases and 33 sequence cases. Sequence single-read increases are at most 0.327%,
and sequence miss increases at most 0.056%. These are deterministic differences,
not dismissed as measurement noise.

Persistent allocation counters stay unchanged except for RTree's changed shape.
At 100,000 entries its allocated block bytes fall from 13,094,144 to 10,847,488,
a 17.2% reduction. Wasm/stable capacities are tabulated separately. Lower
instruction count from avoiding a temporary copy is not necessarily a lower
committed capacity.

## Final qualification

`bash ver1/tools/check.sh` passed on the pinned compiler, including native
workspace tests, build-time codec/schema contracts, SDK qualification and wasm64
access/lifetime compile failures. Focused tests cover the cache invalidation,
revision, ownership, decoding and geometry invariants described above.

The freshly rebuilt quickstart, shop, workflow and world canisters passed the
actual PocketIC app suite. Shop performed root/child V1-to-V2 conversion; the
other applications preserved their contracts across changed-binary keep upgrades.
The async fixture passed callback traps with rollback in both arenas, 64 cleanup
cycles, competing ingress, the in-flight upgrade gate and stopped/drained upgrade.
The [app evidence](../../../ver1/tests/apps/report.json) records artifact hashes and
the exact covered behaviors. This run does not repeat every older low-level DTS
or maximum-capacity qualification.

## Next experiments, in priority order

1. **Store allocation-validation costs.** Profile metadata versus payload reads
   on uncached block access. Single Map and sequence reads barely improve, while
   batches do. Test bounded arena-state reuse or coalesced metadata reads while
   preserving ownership, incarnation, retirement and free/reuse checks. Measure
   this across Map, sequences, Blob and spatial nodes before choosing a cache.
2. **Shared initialization and codec buffers.** Evaluate initialized allocation
   without zeroing bytes that are immediately overwritten, and reusable bounded
   scratch for stable decoding. Preserve zeroed slack, stale-data isolation and
   safe owned results; no new collection-private allocator or unchecked pointer
   interface. Stable Cell reads demonstrate that retained byte lending alone
   does not remove stable-memory copying costs.
3. **Shared Map engine.** Profile encoded-key search, node decoding and narrower
   writes. A typed edit path could remove NodeStore's separate get/put traversal;
   Set and future Map-backed structures should inherit improvements. Keep key
   traversal separate from large values and preserve persistent-edge accounting.
4. **Shared sequence engine.** Consider one eviction/append bookkeeping path for
   full-ring overwrite. Reuse it only where semantics match; prove overflow,
   absolute positions and cursor invalidation before measuring.
5. **RTree traversal and policy.** Add clustered and overlapping windows,
   outside-root misses and internal-gap misses to the IC suite. Distinguish child
   loads from parent continuation reloads. One bounded experiment can skip
   scheduling a parent reload when none of its remaining entries intersect the
   query. The present data does not prove that this alone fixes the miss regression.

Each experiment should retain a fresh matched baseline and change one owning
layer. Keep the shared Store benefits available to new collection implementations
without forcing a common tree algorithm or introducing a transaction journal.
