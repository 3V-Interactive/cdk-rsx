# Retained single-insert attribution

Source examined: main `a1a740a`. This is a read-only source investigation, not a
new profile or an optimization result. The measured case inserts key `100001`
into 100,000 previously committed, deterministically shuffled even keys. Each
trial restores that populated snapshot and runs one untimed no-op update first.

The three trials in the [ordinary benchmark receipt](../2026-10-18-four-way-comparison/final-2026-10-18-130710/summary.json)
agree exactly:

| Control | Endpoint body instructions | Inner timer instructions | Observed whole-call cycles |
|---|---:|---:|---:|
| RSX retained Map | 506,636 | 416,925 | 9,626,310 |
| RSX ordinary heap BTreeMap | 82,084 | 81,560 | 21,821,282 |

The body ratio is 6.17×. It is not a complete-execution instruction ratio, and
cycles are a different measurement. The subsequent
[generated-wrapper observer](../../archive/benchmarks/reports/bench-2026-10-18-133650-whole-instructions.md)
preserves all 7,070 original Sample records exactly, including these body and
inner counts. Its three insertion trials also agree exactly:

| Control | Instructions through generated-wrapper return | Outside the body interval |
|---|---:|---:|
| RSX retained Map | 1,415,382 | 908,746 |
| RSX ordinary heap BTreeMap | 7,512,868 | 7,430,784 |

The second column includes argument handling, the endpoint, reply encoding and
wrapper teardown, plus small observer overhead. The third is its difference
from the unchanged body timer: it does not isolate decoding or prove which
allocation causes the cost. In this exact SDK fixture, the complete-wrapper
instruction result therefore reverses the body-only comparison. It establishes
neither inherent B-tree algorithm parity nor that a different ordinary-heap
allocator/runtime would incur the same overhead. No-op calls are reported
separately and are not subtracted as a supposed fixed baseline.

## What the timers include

[`measure`](../../../bench/four-way/rsx-canister/src/lib.rs) starts its body timer after
argument decoding and request validation; response encoding and teardown follow
that timer. The retained service's [single-key inner timer](../../../bench/four-way/rsx-canister/src/service/mod.rs)
starts after projecting the module's Map handle, but **before** `map.put` admits
the collection and reserves its writer. Thus 416,925 is not isolated B-tree
algorithm cost. In the [heap control](../../../bench/four-way/rsx-canister/src/heap.rs),
the inner timer surrounds ordinary `BTreeMap::insert` and result consumption,
after acquiring the transient `RefCell` borrow.

Retained body minus inner timer is 89,711 instructions; heap's difference is
524. The retained difference contains root access, write-scope setup, maintenance
admission, module field projection, scope teardown and timer edges. Existing
measurements do not divide those 89,711 instructions among the components.

Instruction counters include IC memory-tracking charges as well as executed
Wasm/syscall work. Argument decoding and allocation can touch ordinary heap
regions before the body timer. Earlier lookup diagnostics demonstrated this
timing effect, but their numeric prelude costs must not be assigned to this
different insertion fixture. See [IC accounting](2026-10-18-ic-instruction-accounting.md).

## Exact retained path

1. Generated `root::with` acquires the already-open Store and calls
   [`Actor::update`](../../../ver1/crates/cdk-rsx-store/src/binding.rs).
   It re-admits the root catalog identity/revision, constructs one write scope,
   and calls `reclaim_step(8)` before business work. With this fixture's empty
   retired queue, reclamation checks the saved queue head and immediately stops;
   it does not scan resources or old records. Startup does not reopen or rebuild
   the Store on every call: [`reopen`](../../../ver1/crates/cdk-rsx/src/wasm.rs) reuses it.
2. `self.memory.numbers()?` admits the child Object and projects its compiled
   handle field. Transient service bindings already exist; the root graph is not
   traversed to rediscover the service.
3. [`Map::put → insert → with_writer → reserve`](../../../ver1/crates/cdk-rsx-collections/src/retained/map.rs)
   admits the resource and current root allocation, reads the native header and
   checks available node capacity. At 100,000 and 100,001 entries the reservation
   formula requires the same `[49, 13, 2]` leaf/bottom/upper segments. This case
   therefore takes the no-growth path. The raw receipt confirms unchanged
   allocated blocks (79), allocated bytes (4,216,064), Store high water and Wasm
   memory size. There is no shared-allocator allocation or map relocation here.
4. The exclusive retained callback lends direct memory, and `MapWriter::new`
   reads the header again. Lending the arena is only creating a bounded slice;
   it does not touch every byte. The insertion descends one B-tree path, searches
   at most 15 keys in a node and performs bounded top-down splits when needed.
   A new tree node uses the collection's existing bump/free-list pool. Neither
   tree traversal nor node allocation performs an ownership lookup per record.
5. `MapWriter::finish` saves the 48-byte native header.
   [`with_retained_arena_mut`](../../../ver1/crates/cdk-rsx-store/src/storage.rs) then
   reuses/rechecks root allocation facts and refreshes overlapping cached root
   bytes. At this size the Map root directory is 1,584 bytes; the current generic
   refresh copies the cached range, not just its changed header. Root cache
   overlap enumeration and refresh use temporary Vec buffers. Native node writes
   do not publish a resource revision or run a journal.
6. Scope finalization inspects only pending disposals. This scalar insertion
   changes no retained edges and queues no disposals. Root composition therefore
   does not entail walking the ownership graph for each inserted key.

## What still needs profiling

Prioritize the existing boundaries: root admission plus the empty maintenance
check; child-field projection; reserve/header admission; actual descent/split;
header save plus control-cache refresh. Record exact addresses/selected nodes
and split counts alongside those intervals. The first touch of shared pages can
move between intervals, so do not equate an approximately 80,000-instruction
difference with a measured page count. The current evidence cannot attribute the
remaining inner-timer gap to checks, splits, locality or allocator bookkeeping
by percentage. In particular, blaming whole-map copying or segment growth for
this case contradicts its source path and allocation receipts.

Near-heap insertion remains an optimization target. KEEP preserves the saved
memory image; it does not supply a persistent object layout, safe transient-heap
reset, schema compatibility or migration semantics for arbitrary Rust standard
library graphs. Our current direct native nodes avoid wire encoding, but their
Store admission, ownership lifetime and safe upgrade representation remain
additional machinery whose cost still needs reducing.
