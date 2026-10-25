# Papers that suggest the next Store experiments

Research date: 2026-10-17. These are proposals, not measured RSX improvements.
The starting implementation is commit `acbb2d7`; the accepted performance
baseline is [run 234007](../../archive/benchmarks/reports/bench-2026-10-16-234007-comparison.md).
The application model stays the same: opaque module memory attached to one root,
scoped access, and explicit upgrades. Internal representations can change.

The most useful common idea is to optimize the memory locations an operation
must touch, then make the work inside those locations cheap. The papers below
study CPU caches, persistent memory or SSDs. Their measured speedups do not
predict IC instruction savings. RSX's [ordered memory traces](../2026-10-16-store/2026-10-16-map-memory-attribution.md)
already show that identical byte copies can have very different costs depending
on earlier accesses in the message. A Wasm growth page, OS page, allocator slab
and metered tracking region are different units.

## Ranked experiments

| Priority | Experiment | Expected mechanism | Main qualification cases |
| --- | --- | --- | --- |
| 1 | Node-size pools with nearby slot metadata | Amortize ordinary allocation authority and buddy updates across structural nodes; reduce scattered metadata writes | Map/NodeStore single insert and delete at 10k/100k, split, churn, nested retirement; sequence controls |
| 2 | Packed branch redistribution and merge | Move encoded runs instead of decoding and re-encoding every separator during rebalance | NodeStore single/batch removal; Map/Set remove, pop and clear; custom ordering and reference-bearing keys |
| 3 | Dense routing keys, separate child links | More useful keys per fetched/copied range; eliminate fixed-width per-key length fields | Cold point lookup, small Set, misses, reverse seek, split, key-width sweep |
| 4 | Bounded whole-leaf clear | Remove a covered leaf as a unit instead of repeatedly descending and rebalancing for every entry | Clear limits around leaf boundaries, partial calls, owned references, retained/stable rollback |
| 5 | Slotted variable payloads with compact search metadata | Preserve unchanged payload positions; move only the ordered directory | Long/variable keys and values, growth/shrink, churn, seek/scan, nested references |

### 1. Local pools, without a general allocator framework

Bonwick's slab allocator separates reusable object caches from the backing
allocator. Mimalloc shards free lists by page to improve locality, with distinct
fast and maintenance paths. The useful part for RSX is placement and bounded
reuse, rather than their multiprocessor synchronization. Sources:
[Bonwick, USENIX 1994](https://www.usenix.org/conference/usenix-summer-1994-technical-conference/slab-allocator-object-caching-kernel),
[Leijen, Zorn and de Moura, MSR-TR-2019-18](https://www.microsoft.com/en-us/research/wp-content/uploads/2019/06/mimalloc-tr-v1.pdf).

RSX already has resource-owned private pools in
[`storage/pool.rs`](../../../ver1/crates/cdk-rsx-store/src/storage/pool.rs).
Map still uses ordinary allocations for its nodes. Compare that baseline with
fixed-size node slots in small Store-owned chunks. Compile size classes from the
node profile; locate the free bitmap/list near the nodes it describes. Compare
a few static chunk geometries, not a new application-facing tuning API.

Do not assume the existing 4-KiB pool is automatically suitable: a 3,392-byte
u64 branch fits only once, and a separate control allocation can introduce an
extra cold location. Smaller leaves and larger chunks have different tradeoffs.
Measure new-chunk allocation separately from reuse and measure empty-chunk
release. Avoid eagerly touching all reserved slot bytes; claim and initialize a
slot before granting access. Store still owns the backing allocation, resource
lifetime and reclamation. A private slot must not acquire a public identity that
outlives its owner or silently survive reuse.

### 2. Edit encoded branches directly

FAST and FAIR maintain an ordered B+tree through in-place shifts and rebalances.
Their special failure-atomic ordering handles byte-addressable persistent
memory's partial writes. RSX can borrow the focus on bounded in-place mutation
without adopting that recovery protocol.
[Hwang et al., FAST 2018, sections 3–4](https://www.usenix.org/system/files/conference/fast18/fast18-hwang.pdf).

The current Map routes fixed-width branch keys directly from bytes but still
materializes branches for structural changes. The
[NodeStore replay](../../archive/artifacts/2026-10-16-node-delete-replay/README.md)
identifies substantially more separator materialization with wider branches;
it does not itself measure those instructions. Implement packed split,
redistribution and merge using bounded scratch space and encoded run copies.
Decode only the keys needed by comparison or separator selection. Keep exact
reference ownership bookkeeping when bytes represent handles; moving bytes
must not accidentally add or release their ownership twice.

This is independent of node placement and can be evaluated before changing the
allocator. Measure transient allocations, decoded/encoded keys, changed byte
ranges and complete method-body instructions. A lower decoding count with the
same cold regions may give a smaller win than native CPU timing suggests.

### 3. Pack routing information by use

PAX groups the same attributes together within a page, improving useful data
density while keeping record reconstruction local. CSB+-Trees reduce child
pointer overhead by grouping children contiguously; their segmented and
preallocated variants trade reserved space against copying on split.
[Ailamaki et al., VLDB 2001, section 3](https://www.vldb.org/conf/2001/P169.pdf),
[Rao and Ross, SIGMOD 2000, section 3](https://www.cse.iitb.ac.in/infolab/Data/Courses/CS632/2006/Papers/cache-b-tree.pdf).

The current fixed branch format repeats a two-byte key length followed by the
key and a 16-byte private child link. Test a compiled key array followed by a
child array. Fixed codecs need no persisted per-key length. Route through the
dense key range, then fetch only the selected child link. Keep this comparison
separate from changing fanout so that the effect is attributable.

A second experiment can shorten private links inside a bounded node chunk.
This needs a lifetime/address proof: public generational handles keep their
semantics, and saved cursors must still be invalidated before recycled
private links can be reused. A relative link must have an explicit addressable
range; never silently truncate a wasm64 offset.

Do not immediately require all siblings to remain contiguous. That can turn one
split into copying a large group, exactly the CSB+ update tradeoff. Start with
pool locality and independent nodes. Also, denser keys alone may reduce copying
without reducing IC tracking regions; record both effects.

### 4. Clear complete leaves rather than individual keys

This is an RSX-specific extension of separating object lifetime from backing
allocation, not a claimed algorithm from the slab papers. Bonwick and Adams
describe the layering between object caches and a general resource allocator.
[USENIX 2001, sections 2 and 4](https://www.usenix.org/legacy/event/usenix01/full_papers/bonwick/bonwick_html/).

Current [`Map::clear`](../../../ver1/crates/cdk-rsx-collections/src/map/bulk.rs)
repeats first-entry deletion, costing `O(limit * log(len))` structural work.
Within the same entry limit, remove fully covered leaves together and repair
affected boundary paths in batches. Whole-leaf removal can release the leaf's payload
ledger in a bounded pass; a compile-time reference-free profile skips that pass.
The partial final leaf still needs an ordinary bounded edit. A pool-aware
implementation can return an empty chunk after removing its last live node.

This should preserve the existing meaning of `limit` and the number returned.
It must not hide an unbounded tree walk or postpone required ownership release.
Do not call arbitrary nested-map clearing constant time: reference-bearing
entries and reclamation still require work. Measure aggregate instructions and
the worst single call, including empty-pool release. This algorithm is a stronger
first step than adding a generic allocator reset that cannot express those
ownership obligations.

### 5. Extend slots to variable data carefully

Bf-Tree's sorted metadata directory is separate from key/value bytes, allowing
insertion to move metadata rather than entire records. It also uses key prefixes
and short look-ahead bytes to avoid some full-key reads. Its mini-pages and leaf
pages share a layout. These are relevant local representation ideas from a Rust
implementation; its SSD buffer pool is a different storage architecture.
[Hao and Chandramouli, PVLDB 17(11), 2024, sections 3.2 and 3.5](https://www.vldb.org/pvldb/vol17/p3442-hao.pdf).

RSX's fixed reference-free value slots already preserve unchanged values. A next
variant can append or reuse variable payload extents and compact only when
needed, while maintaining a dense sorted directory. Track fragmentation and
compaction tail cost, not only average insertion. Optional ordered key summaries
need a compiled codec contract: arbitrary encoded bytes are not necessarily in
Rust `Ord` order. Do not hash keys and use hash order as a substitute for the
user's comparator. Keep compact/full node handling shared where practical.

## What does not transfer

IC rollback already provides atomicity for a failing execution. PM cache flushes,
fences, redo/undo logs and crash-tolerant intermediate node states solve a
different problem. Likewise, these single-threaded scoped operations do not need
reader/writer latches, hazard pointers or per-CPU magazines. This does not remove
the need to invalidate cursors or prevent references from crossing a write or
`await` boundary.

FPTree deliberately retains leaves in persistent memory and reconstructs its
DRAM inner index after recovery. That startup rebuild is unsuitable for RSX's
large root graphs. It is useful evidence that persistence placement is a
separate design choice, not a reason to add a full-tree startup scan.
[Oukid et al., SIGMOD 2016, accepted-paper record](https://d-nb.info/1266178864/34).

Bf-Tree's WAL, background eviction, probabilistic record cache and disk-page
mapping table are not proposed here. Neither its Rust implementation nor native
throughput proves an IC instruction advantage. In particular, filling a read
cache from a query must not become an unexamined persistent write path.

## Measurement gate

Use one frozen Wasm and fixture per candidate, restoring the same populated
snapshot before each point operation. Include both retained and stable storage,
separate-call cold operations and same-call batches, 100/10k/100k sizes, ordered
and scattered keys, splits, merges and allocation reuse. Track method-body and
inner instructions separately. Instrumented phase intervals are diagnostic;
acceptance uses uninstrumented artifacts.

For allocator and layout candidates, also record translated physical address
ranges, first-read versus first-write behavior, backing capacity, reserved and
live Store bytes, and data-structure occupancy. Header-relative alignment alone
does not establish alignment in the IC backend. Compare shared-layer controls
(sequences, Cell, Blob and RTree), not just Map. Keep a change only after the
broader suite and ownership/upgrade/rollback qualification; preserve rejected
measurements as evidence without leaving alternate production implementations.
