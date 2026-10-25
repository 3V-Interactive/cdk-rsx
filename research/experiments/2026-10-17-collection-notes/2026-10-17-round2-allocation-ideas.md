# Round 2: local allocation metadata and small admission caches

Research only, 2026-10-17. The control is `d8635bf`, measured by
[005041](../../archive/benchmarks/reports/bench-2026-10-17-005041-comparison.md). These are experiment designs,
not accepted changes or measured wins. They narrow the earlier
[paper survey](2026-10-17-storage-papers.md) to the current allocator/cache work.

The [IC cost model](2026-10-17-ic-memory-cost-model.md) identifies two distinct
remote-write mechanisms: free-list neighbor maintenance and live allocations'
owner-membership links. Its corrected ordered trace is from the earlier
`acbb2d7` implementation, so exact current attribution needs a fresh trace.
Optimizing one mechanism does not automatically fix the other.

## 1. Select free space from local summaries instead of intrusive links

Two primary implementations give useful building blocks:

- Jemalloc's hierarchical bitmap locates an available bit through summaries and
  propagates changes upward when a child word changes between empty and
  nonempty. It avoids scanning every bit to find available capacity.
  [Pinned bitmap implementation](https://github.com/jemalloc/jemalloc/blob/6390a79a935f2f32169d18fcb680b3a97a076e30/include/jemalloc/internal/bitmap.h#L223).
- `buddy_alloc` keeps a separate tree whose nodes summarize the largest
  available allocation beneath them; allocation descends the tree and free
  updates ancestors. Allocation metadata need not be embedded in neighboring
  free payloads.
  [Pinned implementation design](https://github.com/spaskalev/buddy_alloc/blob/53adbbbf7844655cac26c6050115098bd7fe8327/README.md#implementation).

**RSX experiment:** replace ordinary intrusive free-block membership with an
arena-local availability tree or per-order hierarchical bitmaps. The current
1-MiB arena already has an 8-KiB buddy-state table. Try keeping summaries there
before introducing another metadata allocation. A 256-byte minimum block gives
only 12 tree edges inside an arena; stop propagation when a summary is unchanged.
Use a bounded hierarchy of eligible arenas or bands to select an arena without
a global scan. Update its summary only when availability changes.

The intended win is removing writes to a distant free-list head's `prev` field
and to arbitrary coalesced buddies' list neighbors. A few more instructions
inside already accessed metadata may be preferable to a new cold region.
Compare a simple byte summary against a packed representation only after this
placement effect is established.

Correctness obligations remain explicit: coalesce only eligible free buddies,
keep allocation groups in separate eligibility domains, initialize summaries on
growth, and maintain authoritative live-start/incarnation checks. A global
availability summary must not accidentally advertise space reserved to a group.
This change does not replace owner-membership tracking or reference cleanup.

**Do not mistake TLSF for this change.** Its class-selection bitmaps speed up
finding a nonempty size class, but the inspected implementation still removes
blocks by writing both free-list neighbors. Replacing the size-class search alone
would leave the traced remote-write mechanism intact.
[Pinned TLSF removal/insertion](https://github.com/mattconte/tlsf/blob/deff9ab509341f264addbd3c8ada533678591905/tlsf.c#L570).

## 2. Separate cold owner-membership links from read admission

This is an RSX layout proposal, borrowing external allocator metadata's
separation of concerns rather than claiming a ready-made ownership algorithm
from those sources. A resource still needs bounded enumeration of its allocations
for retirement; silently abandoning that index is not an optimization.

**Smallest screen:** move the backward membership link into a dense side column
indexed by allocation-start granule. The successor's link update then writes
compact metadata instead of its remote payload header. Keep the forward link
and existing enumeration semantics initially; measure their remaining writes
separately. Pack side columns across arenas so several affected links can share
tracking regions. Keep side-link reads out of ordinary checked payload admission:
readers need liveness, owner, incarnation and bounds, not retirement-list links.

The direct-index space tradeoff is simple arithmetic, not a benchmark:

| One side entry per 256-byte granule | Capacity per 1-MiB data arena | Address condition |
| --- | ---: | --- |
| 64-bit backing offset | 32 KiB | Preserve the backing's existing address domain |
| 32-bit backing-local granule index | 16 KiB | Explicitly bound and check the representable backing; account for any reserved null encoding |

An arena-local 16-bit index cannot represent an arbitrary predecessor in another
arena. A narrower representation is valid only after changing membership
organization or establishing the relevant address bound; never truncate a
wasm64 address. Native backends also need to obey any newly declared limit.

A new table is worthwhile only if it reduces distinct accessed/dirty regions.
One cold side table per arena can merely move the same first-write charge.
Preserve the packed live-start band, reserve future side bytes without eagerly
touching them, and initialize reused entries before publishing live authority.
Changes to list membership and allocation liveness must remain in the same
execution. No journal is needed: IC rollback remains the transaction boundary.

## 3. Keep several admitted facts inline, spill lazily

LLVM's `SmallDenseMap` demonstrates an inline small-buffer representation before
allocating larger storage. It supports the representation idea, not a specific
RSX eviction policy or an IC speedup.
[Pinned LLVM source](https://github.com/llvm/llvm-project/blob/b6f2ae8a05258e7e015f5b3233c41e3ce79d4363/llvm/include/llvm/ADT/DenseMap.h).

The cache lane's proposed four inline entries plus the existing lazy `BTreeMap`
spill is a useful narrow screen. Small scopes may avoid allocator traffic;
larger working sets keep bounded storage and ordered lookup. It needs no new
hash policy, unsafe storage or runtime configuration. Preserve exact keys,
updates and invalidation across both representations. Promotion from spill must
not duplicate a key or retain a stale authority fact.

Measure the cost of inspecting all four entries on a spill lookup, scope
construction/copying and concrete cache/stack size. Four pinned entries also
change eviction from the current one pinned entry; that is a separate source of
performance differences. Cover each inline hit position, spills, working sets
beyond the admission limit, removal/reinsertion, mutation, stale handles and
scope reset. Start with safe optional entries. Only consider uninitialized
storage if actual Wasm shows initialization is material and its additional
lifetime proof is justified.

## IC acceptance conditions

These sources describe native allocator/cache behavior. They do not establish
IC instruction savings. In the inspected target, first mapped access and first
dirtying of a 64-KiB region can dominate a tiny metadata operation. Stable first
reads also depend on 4-KiB source-page history; a dense layout can trigger a
second-read path earlier. See the pinned source and same-binary probe in the
[cost model](2026-10-17-ic-memory-cost-model.md).

Record actual translated addresses and ordered reads/writes, including transient
heap/stack effects. Compare cold single allocation/free, reuse, coalescing, group
release and large retirement against the same committed fixtures. Include sparse
reads to catch side-metadata admission regressions, plus full scans to expose
cache spill costs. Report reserved capacity, live bytes, complete method-body
and inner instructions separately. Choose the simplest measured winner; no
concurrency machinery, garbage collector or local rollback protocol is proposed.
