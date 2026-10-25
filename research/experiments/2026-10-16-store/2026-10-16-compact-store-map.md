# Compact Store authority and Map access

The [insert investigation](2026-10-16-map-insert-profiling.md) motivated this pass;
its instrumented attribution later required corrected reproduction after a
collector-aliasing finding. Source inspection shows that a normal tree lookup
also accesses allocation metadata. This implementation
targets that shared access cost and avoids rewriting unchanged scalar values.
Root ownership, opaque module memory, scoped services and explicit upgrades keep
the same application interface. The [16 October full benchmark](../../archive/benchmarks/reports/bench-2026-10-16-234007.md)
and [comparison](../../archive/benchmarks/reports/bench-2026-10-16-234007-comparison.md) report the accepted
iteration's improvements, remaining regressions and memory tradeoffs.

## Implemented changes

Store format 9 replaces the 96-byte allocation header with 64 bytes. Length,
order and flags use widths established by allocator geometry; identity,
incarnation, allocation-list links and group membership remain. Live authority
comes from an independent bit, so allocation magic is removed. The format has
no compatibility reader or migration from earlier prototype images.

Each backing groups 32 one-MiB data arenas with one metadata band. Its layout is
16 KiB of live-start bitmaps, the first 8-KiB buddy tree and data arena, the other
248 KiB of buddy trees, and the other 31 data arenas. The bootstrap shrinks to its compiled 512-byte layout,
so initial descriptors and root allocations remain near the live authority.
Arena counts are checked at open and updated on growth. Compiled band arithmetic
replaces the per-arena magic reads and location cache. Ordinary admission still
checks the current live bit, identity, owner, incarnation and requested extent;
those are changing state, not facts the build can establish.

All band metadata is reserved at its first arena, but unused data arenas are
not grown. The first arena therefore needs 244.5 KiB more logical reservation
than format 8, before backing-specific growth rounding. Each authority band is contiguous, not guaranteed to
occupy one IC tracking region: band alignment and the retained base matter.
No new allocation occurs per map for this authority. Private structural pools
also gain the header space, permitting slots up to 3,968 bytes.
Collection authors share a compile-time block-alignment guarantee and the
`read_private_block_with` owned-decoding helper over the existing private access
contract. Sequence uses that helper; no new persisted capability table is added.
Checked free also carries its initially admitted allocation metadata through
release instead of rereading its live bit and header within the same operation.

Map now admits its public resource and checks the root allocation before
descent, then follows private links through that shared interface. Links stay
16 bytes: two aligned offset bits select the compiled compact-leaf, full-leaf
or branch extent. Tags are stripped before ordinary Store allocation/free/root
operations. Persisted links cannot use the untagged root form. The 48-byte node
header records initialized slab capacity in its previously unused bytes 28..32;
there is no link or header growth. Leaf entries prove exact private value,
ledger and cursor-window ranges. Writes still publish revisions, checked
allocation/free and physical backing bounds remain, and raw cursors check
resource identity/revision before saved links or bytes. The Map schema changes
without a compatibility reader. This is private access to ordinary allocations,
not adoption of the sequence engine's pool slots.

Map branches route through encoded separators without constructing complete
owned key and child vectors. Fixed-width keys use a compiled binary-search
stride; variable-width keys use a bounded sequential pass. The codec comparison
preserves the key's ordering. Mutations decode an owned branch when a split,
rebalance or separator change requires it. Unchanged ancestors are not rewritten.
Deletion carries minimum-change, occupancy and root-collapse results upward,
avoiding unnecessary child/root reloads. Leaf metadata remains bounded
owned state, and a changed leaf still rewrites its index.

Fixed-key branches allow up to 128 separators within a 3,968-byte budget;
variable-key branches and leaves remain limited to 32. The codec width can lower
those limits. These are ordinary Store allocations, not private pool slots.
Wider branches trade larger reads and split writes for fewer levels to traverse.

When both key and value codecs declare zero reference depth and values have a
nonzero fixed canonical width, the compiler selects reusable payload slots.
Unchanged values keep their offsets; new values occupy holes derived from the
existing leaf entries. There is no additional persisted slot bitmap, free list
or high-water field. The compiled codec contracts and Map writers establish the
slot shape without repeating width, reference or alignment checks for every
entry. An insert with capacity writes its new value and index, without gathering
and rewriting unchanged values. Value offsets need not follow key order, so
cursors derive bounded prefetch windows from their actual ranges.

If all of a leaf's fixed-value slots fit within 3,968 bytes, its slab reserves
that capacity up front. Compact roots reserve only their compact capacity;
larger profiles retain demand growth. Subsequent payload writes cover live bytes;
fresh allocations retain Store's zero initialization of reserved capacity.
The reservation needs no per-slot metadata. It avoids intermediate growth while
a leaf fills, in exchange for space.

Splits, capacity growth and cross-slab rebalancing can still repack. Variable,
reference-bearing and zero-width value profiles keep the generic packed path.
Exact lookup and key-only search retain their separate payload-access behavior.
Map's changed representation uses a new schema identity, with no legacy adapter.

## Boundaries and evidence

The [initial full diagnostic](../../archive/benchmarks/reports/bench-2026-10-16-224417.md) put all 544 KiB of
metadata before arena data and kept a 16-KiB bootstrap. Its Map operation costs
improved, but ordinary scope admission became more expensive because descriptor
and root allocations moved into additional regions. That candidate passed
[correctness qualification](../../archive/artifacts/2026-10-16-compact-access/qualification/qualification.md)
and was rejected on performance. Reordering the layout corrected that placement
mistake. The initial results remain experimental evidence, not the final benchmark.

The [next full matrix](../../archive/benchmarks/reports/bench-2026-10-16-230515.md) confirmed better point
operations after that correction, but exposed material deletion and allocation/
free regressions. It was also superseded. The next checkpoint moved the first
buddy tree beside live authority, narrowed each band to 32 arenas and deferred deletion ancestor work
until an actual structural or separator change. A successful point benchmark
alone is not the acceptance gate for a shared Store change.

The [focused follow-up](../../archive/benchmarks/reports/bench-2026-10-16-232230-focused.md) recovered those
Map/Set deletion and sequence/Cell/Blob paths. It still recorded NodeStore
deletion and a few stable batched-read regressions. Its source and artifacts are
[archived](../../archive/artifacts/2026-10-16-compact-access-local-buddy-delete/checkpoint-provenance.json).
The current implementation adds collection admission followed by private
internal access; the focused result does not substitute for its full qualification.

NodeStore removal is a namespace equality check followed by Map removal. A
reproducible [structural replay](../../archive/artifacts/2026-10-16-node-delete-replay/README.md)
of its monotonic-serial fixture found minimum-occupancy branch
merges after the fanout increase. With matched free counts, one removal decoded
414 branch keys versus 178 before, and encoded 285 versus 113; the batch decoded
12,305 versus 5,010 and encoded 8,370 versus 3,513. Wider rebalance materialization
is therefore a candidate contributor, not a measured instruction attribution.
Buddy-metadata first touch may also contribute. This explains an intermediate
checkpoint's structural work; the final report separately measures the remaining
NodeStore regressions.

This pass changes the shared allocator and the collection's own representation,
not application services or the async runtime. It adds no journal, persistent
cache or runtime plugin mechanism. Freed capacity remains reusable; physical
memory does not shrink. The independent live authority still rejects fabricated
headers in old interior bytes after coalescence and reuse.

The [current storage format](../../archive/docs/ver1/docs/storage-format.md) and
[Map guide](../../archive/docs/ver1/docs/map.md) describe the implementation. The
[whitepaper](../../archive/docs/ver1/design/kernel.md) and
[locality design](../../archive/docs/ver1/design/automatic-locality.md) record its tradeoffs.
The current implementation passed [correctness qualification](../../archive/artifacts/2026-10-16-compact-private-access/qualification/qualification.md)
on newly built artifacts: native/static contracts and all 13 actual PocketIC
Wasms, including upgrades, rollback and installation time slicing. The complete
matrix contains 6,012 exactly repeated samples: 1,966 of 2,004 operation/size/
placement rows improve against the original control, while 38 regress.
The comparison lists every regression and distinguishes the combined redesign
from the final private-access stage. This is an accepted prototype iteration,
not a claim that each workload is faster or uses less memory.
The [independent review](2026-10-16-compact-access-review.md) distinguishes
the completed qualification and numeric audit from the rejected checkpoints.
The [private-access review](2026-10-16-private-map-access-review.md) records the
internal link, extent, lifetime and upgrade proofs behind the shared access path.
Earlier format-8 results describe their frozen sources; they do not qualify this
format or establish its performance.
