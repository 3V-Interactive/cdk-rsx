# Hylix kind-sized Map nodes and bounded allocation prefixes

Isolated candidate on `3e3215de`. It keeps the selected B-tree capacities,
comparison order, packed planes, split/removal algorithms and owning carriers.
Leaves reserve their full key/value capacity without a child plane; branches
reserve all three planes. Map and Set use the same implementation.

For `Map<u64,u64>`, capacity remains 31. Leaf payload is 504 bytes and branch
payload is 1,016 bytes. Adding the arena's 16-byte allocation header selects
1,024- and 2,048-byte classes respectively. The previous implementation selected
the latter for both kinds. This changes allocation density and persisted node
extents intentionally; old/new byte images are not a correctness comparator.

The general object-safe API is:

```rust
fn read_prefix_with(
    &self,
    block: Block,
    max_len: usize,
    visit: &mut dyn FnMut(&[u8]) -> Result<()>,
) -> Result<()>;
```

It validates the real allocation identity and visits exactly
`min(logical_length,max_len)` initialized raw bytes once on success. Zero maximum
still validates a nonnull generation; NULL visits an empty slice. Provider read
failures never invoke the visitor. Spare bytes are not live rows or owning edges.
The default calls the wrapper's `len` and `read_with`, preserving observation.
Arena's active contained path validates the header and lends the prefix under
one segment pin, including a short allocation at a segment edge. Crossing reads
release that pin before assembling a fully initialized workspace. There is no
fabricated Block, provider bypass, new unsafe code or persistent metadata.

Every Map reader uses this bounded visit and checks the header and full extent
required by its declared leaf/branch kind before plane indexing or owner decode.
Only live rows are interpreted. Mutable structural workspaces and retirement
keep their existing loan boundaries. Comparators may make nested immutable
reads through their supplied provider, including the all-pinned fallback.
Codec span zeroing, padding and ownership transfer are unchanged.

Both runtime source policies already hash the changed source files, so compiled
root contracts bind this representation change. There is no legacy reader or
migration branch. Nyxus runtime source is unchanged. The candidate whitepaper
documents the primitive and node layout.

Native qualification uses the pinned compiler, full locked/offline SDK/RRT/RRts
metadata, all three builder CLIs, source guards and the exclusive NativeA lease.
The screen covers Hylix/Collections/Store/Nyxus/ABI and the four RRts libraries,
including model/randomized ownership and bulk-conversion tests. Added checks
exercise short/zero/stale/null/default-wrapper semantics, partial provider fill
failure, segment-edge fusion, crossing pin release, kind extents before decode,
allocation sizes through split/rebalance/collapse, and owned-key nested reads
with one cache entry. Receipts/logs live in
`rrt/tmp/hylix-round3-20261021/leaf-prefix-map/` outside the sparse source tree.
The native screen passed 238 SDK checks (193 native, 45 docs) and 139 RRts checks
(134 native, five docs), with no failed or ignored checks and matching before/
after source guards. Full metadata resolved 138/180/175 packages respectively;
all three builder CLIs passed. The retained first-attempt failure was a fixture
that changed a leaf into a branch in its existing short backing; it now gives
the branch its separately sized backing, matching actual root construction.

Cost hypothesis: denser leaves may reduce stable footprint, stable/heap segments
and touched metering regions. Branch geometry is unchanged. Prefix clamping and
kind-bound checks add ordinary work; crossing prefixes still copy. This is not
a performance claim. Matched populated-map and Heavy16 qualification belongs to
the central build owner; this lane runs no canonical builds or full benchmark.
