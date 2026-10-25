# Decoded allocator metadata experiment

Base: `9be1a6b324a263e1794a71071bde17a44adce01b`.
Branch: `experiment/db-layout-metadata-20261021`.
Date: 2026-10-21. Main is read-only for this lane.

## Primary-source research and choice

* [LMDB allocator source](https://github.com/LMDB/lmdb/blob/mdb.master/libraries/liblmdb/mdb.c):
  `mdb_page_alloc` consumes an in-memory list of reusable page numbers before
  advancing the unallocated frontier. It merges eligible persistent free-tree
  records into that list rather than editing the persistent tree for every
  allocation. Same-transaction loose pages also have a cheap reuse path. Its
  reader-generation rules are necessary for LMDB snapshots; copying that
  transaction machinery into the IC actor would add work without serving our
  synchronous frame lifetime.
* [MDBX architecture](https://libmdbx.dqdkfa.ru/docs/en/deep-dive/architecture.html):
  reusable pages live in a persistent GC tree keyed by retiring transaction,
  with FIFO or LIFO selection; tail/loose reuse avoids some GC work. Searching
  for contiguous multi-page runs has bounded scan/merge costs. The useful
  principle here is cheap local reuse plus amortized metadata publication,
  rather than introducing an extent search tree for our power-of-two slots.
* [SQLite file format, freelist](https://www.sqlite.org/fileformat.html#the_freelist):
  trunk pages aggregate many free page numbers; free leaf pages need no reads
  or writes merely to remain free. Grouped allocator metadata can be cheaper
  than individually visiting each free page. Replacing our free-slot headers
  with trunk pages would be a separate format and lifetime experiment.
* [PostgreSQL free-space map](https://github.com/postgres/postgres/blob/master/src/backend/storage/freespace/README):
  a compact approximate per-page map and maxima tree find pages with enough
  space; its search cursor also encourages sequential use. The map is a
  recoverable hint, not the allocation authority. Our exact class bins already
  identify a usable slot directly, so a bitmap or maxima tree would add search
  and bookkeeping before an equivalent allocation. Collection-owned page
  placement is tested independently by the owner-page lane.

Inference for this IC workload: keep the current shared class slabs and LIFO
reuse, and remove repeated anchor access from each allocation/free. Stable
storage slack is acceptable; metered lookup/copy work is the target. This
candidate isolates that change without adding per-collection owners, bitmap
scans, a journal, coalescing or an alternate allocator.

## Candidate and invariants

`Arena` contains one inline disposable decoded cache: frontier, generation,
53 three-word bins, a dirty-class mask and a common-field dirty flag. It needs
about 1.3 KiB and no independently allocated backing. Format initializes it;
open reconstructs it from the stable anchor. Open reads 1,352 bytes instead of
80 bytes, once, and retains the existing format/root checks. The stable layout,
`RSXBUF01` tag and public `Storage` contract are unchanged.

Allocation/free use typed cached fields. In a writable frame, completion writes
the frontier/generation pair once and each changed bin once, then runs the
existing final segment flush. Store still finalizes module records and retires
owners first. Small classes keep the existing aligned class-local slabs and
exact LIFO reuse order. Stale generation, live-header, class/capacity, logical
length and address checks remain on block access. Generation exhaustion still
rejects before allocator mutation. Ownership and counts remain with their
existing layers.

Committed stable bytes remain authoritative. Unscoped operations synchronously
publish changed allocator fields. Clean decoded fields can survive completed
writable frames because Arena exclusively owns the provider and these helpers
are the only writers of cached anchor fields. `set_root` changes disjoint bytes.
Frame discard, including query completion or unwind, invalidates the decoded
cache; a later operation reloads committed bytes. Extraction still rejects an
active frame and drops all working-set backing. The inline cache owns no heap
pointers or business state and adds no allocation that can survive into KEEP.

Data/header eviction can write stable bytes before allocator publication within
the same frame, just as ordinary buffered mutations can. The IC still owns
atomic message rollback. Failed persistence aborts; no native local journal or
weaker returned-error recovery was added. Native tests restore the host image
where partial writes actually reached the provider.

No RRT/RRts graph, admission, scheduling, fairness, budget, retry, work-limit or
collection geometry code changes. No production guarantee is intentionally
omitted by the candidate. Actual Wasm lifecycle/upgrade/rollback and matched
Heavy16 performance remain qualification gates owned by the parent lane.

Integration note: the owner-page candidate must obtain grouped-slot generations
through this same cache authority. Direct `GENERATION_AT` writes would stale the
cache. This isolated patch removes the old private `word`/`persist_word` helpers;
combine the generation path explicitly if both candidates are selected.

## Focused results

All 57 stable native tests and four compile-fail doctests pass with
`working-set-profile`. This includes mixed allocate/free/resize/reopen,
generation exhaustion before mutation, corrupted roots/headers, bounds,
failure-abort/native restoration, nested views and cache backing release.
The 54 selected stable consumer tests also pass: 42 Collections tests cover
ordered/sequence/shared-cell/named layouts, ownership and typed transformations;
12 Store tests cover module finalization, orphan retirement, conversion and
read-only frames.

Two added tests cover the publication boundary:

* 100 allocations and 34 frees with a one-segment cache repeatedly evict data,
  then reopen, query every live row, reject every stale handle, consume the
  exact persisted LIFO free list and continue the persisted slab cursor.
  The frame performs exactly one anchor read and one anchor write.
* A discarded non-evicted frame allocates another class and frees a committed
  row. Neither change reaches stable bytes. Later frontier/generation/free-list
  use reloads committed state. A manually entered read frame rejects allocator
  mutation and completion without writing.

The one-slot diagnostic records provider/cache traffic, not IC instructions:

```text
anchor_reads=1 anchor_writes=1
WorkingSetStats { hits: 361, misses: 9, evictions: 8,
  reads: 9, read_bytes: 36864, writes: 9, written_bytes: 24080,
  crossing_reads: 0, peak_segments: 1, uncached_reads: 0,
  dirty_bytes: 2984, dirty_flush_visits: 1, peak_dirty_segments: 1 }
```

Do not infer a Heavy16 gain from these provider counts. The larger open read,
inline-cache heap touching and final per-class serialization must be included
in complete metered measurements. The IC reviewer found no source-level
blocker and confirmed these limits; a 1.3 KiB cache need not add a newly charged
64 KiB region if placed with already touched kernel state.

## Reproduction

All native Cargo uses the pinned environment, checksum freshness, the shared
native target and the exclusive `native-b.lock` lease:

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/ver1/target
source ver1/tools/env.sh
flock /srv/shared/code/icrustmem/rrt/tmp/db-layout-20261021/native-b.lock \
  cargo metadata --manifest-path ver1/Cargo.toml --locked --offline --format-version 1
flock /srv/shared/code/icrustmem/rrt/tmp/db-layout-20261021/native-b.lock \
  cargo metadata --manifest-path rrts/Cargo.toml --locked --offline --format-version 1
flock /srv/shared/code/icrustmem/rrt/tmp/db-layout-20261021/native-b.lock \
  cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-stable \
    --locked --offline --features working-set-profile -- --nocapture
flock /srv/shared/code/icrustmem/rrt/tmp/db-layout-20261021/native-b.lock \
  cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-store --test stable \
    -p cdk-rsx-collections --test stable --test stable_sequence \
    --test stable_shared_cell --test stable_ownership --test stable_named \
    --test stable_transform --locked --offline
```

Both full locked offline metadata resolutions passed. Final stable build took
0.86 s with the warm shared target; tests took 0.08 s across their test binaries
and doctests. The consumer test build took 6.53 s and execution took 7.25 s.
Ignored raw logs and resolved dependency JSON
are in `rrt/tmp/db-layout-20261021/metadata/` of the main checkout. No Wasm build
or Heavy16 run was performed by this lane.
