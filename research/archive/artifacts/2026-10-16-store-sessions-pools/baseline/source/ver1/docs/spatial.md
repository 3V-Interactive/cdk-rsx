# Persistent spatial indexing

`collections::spatial::RTree` is an actual independently allocated R-tree. It is
included to qualify the collection extension boundary with something structurally
different from an ordered map. It uses the kernel's shared allocation, resource
ownership, checked block identities, transactions and reclamation membership.
There is no map wrapper or serialization of the entire tree.

## Application interface

```rust
use cdk_rsx_store::{Store, Persistent, MemoryContract, Result, VecMemory};
use cdk_rsx_store::collections::spatial::{RTree, Rect};
use cdk_rsx_store::module::Module;

mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct World {
        pub(super) objects: RTree,
    }
}
use v1::World;

fn world() -> Result<()> {
    let mut memory = Store::format(VecMemory::new())?;
    let world = Module::create(&mut memory, |commit| {
        Ok(World { objects: RTree::create(commit)? })
    })?;

    world.update(&mut memory, |commit, root| {
        root.objects.insert(commit, Rect::new(10, 20, 30, 40)?, 501)?;
        root.objects.insert(commit, Rect::point(15, 25), 502)
    })?;

    let query = Rect::new(0, 0, 20, 30)?;
    let page = world.read(&memory, |read, root| {
        root.objects.search_page(read, query, 100, 32, None)
    })?;
    for found in page.entries {
        println!("entity {} intersects {:?}", found.value, query.bounds());
    }
    // If page.next is Some(cursor), pass it to the next search_page call.
    // An empty page can still carry a continuation when its node budget expires.
    Ok(())
}
```

The boundary derives its revision from `v1`, following the application
[`memory/vN.rs` convention](memory-conventions.md).

The tree handle implements `Codec` and `FixedCodec`, so a generated module record
can contain an `RTree` field. Its reference visitor reports the tree resource;
ordinary record/reference bookkeeping protects a referenced tree from retirement.
Each leaf stores an application `u64` identifier. The associated entity records
can live in a separate map or cells, allowing their schema to evolve separately
from the spatial index. Entity IDs are scalar application identifiers, not
retaining kernel resource references; the application maintains consistency
between its entity store and spatial index in the same transaction.

`Rect::new(min_x, min_y, max_x, max_y)` rejects reversed bounds. Coordinates are
signed 64-bit integers. Zero-area rectangles and points are valid; intersection
includes boundaries. `insert` is a multimap operation: repeated identical pairs
produce repeated results, and `remove` deletes one exact occurrence. Results
have no ordering guarantee. There is no implicit deduplication or uniqueness
index.

## Storage and algorithm

One descriptor uses collection kind `30` and an explicit layout schema. It stores
the root block, entry count and height. The tree allocates fixed 400-byte node
payloads from the common allocator. Each node has a 16-byte header and room for
eight 48-byte entries: four `i64` bounds and either a scalar value or a durable
child `BlockId`. The allocator's headers and allocation-size rounding are
additional overhead; a 400-byte payload is not a promise of a 400-byte physical
allocation.

Insertion chooses the child with least bounding-box enlargement, then least
area, with deterministic ties. Overflow performs a quadratic seed selection and
quadratic distribution into groups of at least four entries. Parent bounds are
updated along the insertion path. Root splits allocate one new root. Only the
visited path and newly split siblings are rewritten. Splitting examines nine
entries, so its local work is bounded independently of tree size.

Area arithmetic uses `u128`: an axis width can be `2^64 - 1`, and the product
still fits. Seed comparisons explicitly handle the overflow in the sum of two
areas; extreme coordinates do not wrap or pass through floating point. No NaN
normalization or floating-point ordering contract is involved.

Removal searches candidate bounding boxes for an exact pair and condenses the
affected path. Underfilled nonroot nodes detach, and their remaining entries
are reinserted at the same tree level. Healthy subtrees remain intact; deletion
does not flatten and rebuild them. Ancestor bounds are recomputed, empty nodes
are freed, and single-child roots collapse. Search, reinsertion and root-collapse
node loads all consume the supplied removal budget. Budget exhaustion rolls the
whole operation back.

## Bounded queries and mutation safety

`search_page(read, rect, result_limit, node_budget, cursor)` limits both output
entries and node loads. Each node contains at most eight entries. Limiting only
results would leave a sparse or negative query unbounded, so a positive node
budget is mandatory. Bounding-box overlap makes total traversal data-dependent;
worst-case queries can visit the whole tree. This implementation does not claim
logarithmic intersection queries for arbitrary spatial distributions.

A continuation holds the resource identity, descriptor revision, rectangle and a
stack of at most 64 node positions with explicit depths. It has a bounded Codec
and survives a memory reopen. Any committed mutation invalidates outstanding
cursors with `StaleCursor`; aborted transactions restore their validity. Cursor
bytes are trusted application continuation state, not an authenticated token for
arbitrary external clients. The host should keep them server-side or provide its
own authenticity boundary if exposing client-held cursors.

Removal has a finite default node-load budget of 65,536. The explicit
`remove_with_budget` variant counts traversal, condensing/reinsertion and root-collapse loads against the
supplied bound. Exhaustion aborts the transaction. It is not a resumable deletion:
retry with an appropriate budget or use a different application index if the
workload regularly exhausts it. Maximum tree height is 64 levels; an insertion
that would exceed it returns `Capacity` and rolls back.

Persistent mutation errors trap immediately. The IC restores the entire execution;
native recovery tests supply a host snapshot. Store does not provide local undo.
The spatial module does not change async or callback machinery.

## Qualification

`tests/spatial.rs` covers randomized split/query equivalence to a brute-force
multiset, one-node query budgets, cursor serialization/reopen/invalidation,
removal and reinsertion, duplicates, root collapse, owner/schema checks,
transaction failure, pruning and bounded full retirement. Extreme-coordinate
arithmetic also has a direct unit test. Benchmarks compare spatial results with
brute force and report actual node visits; native timings alone do not establish
IC performance.

Further spatial improvements can stay within this module: larger fanouts,
layout profiles, R*-tree split/reinsertion policies, bulk loading,
nearest-neighbor queries and cache-aware traversal. Changing
a published node representation requires a new schema and explicit migration;
it does not require redesigning the common memory allocator.
