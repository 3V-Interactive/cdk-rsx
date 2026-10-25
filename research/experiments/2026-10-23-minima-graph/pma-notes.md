# 2026-10-23 — mutable graph packed-page experiment

Candidate worktree: `playground/minima-graph-20261023/pma`, branch
`experiment/minima-graph-pma-20261023`. Baseline algorithm/test commit:
`be25f05e`; common architecture/source-policy and oracle changes precede it.
Only the graph candidate and its tests are implementation-owned here. Main and
the protected research document were not read or modified by this work.

## Research and scope

Primary sources read:

- Brian Wheatman and Helen Xu, *Packed Compressed Sparse Row: A Dynamic Graph
  Representation*, HPEC 2018:
  <https://people.csail.mit.edu/hjxu/papers/pcsr.pdf>.
- The authors' public implementation and subsequent-project notice:
  <https://github.com/wheatman/Packed-Compressed-Sparse-Row>.
- Erik Demaine, *Cache-Oblivious Algorithms and Data Structures*, ordered-file
  maintenance and B-tree sections:
  <https://people.csail.mit.edu/edemaine/papers/BRICS2002/paper.pdf>.

PCSR keeps sorted adjacency in a PMA with gaps, grows rebalancing ranges through
an implicit hierarchy, and updates vertex markers moved during redistribution.
The source paper explicitly permits a whole-array rebalance and says its
prototype did not implement deletion. The public repository points to parallel
PMA and Terrace successors. This experiment implements deletion itself and
borrows sorted storage, shared packing and slack. It is not PCSR, an exact PMA,
or a parallel implementation, and does not claim their amortized bounds.

## Rejected starting design

A global stable PMA with vertex sentinels would keep compact 16-byte edges, but
a point mutation could scan/write a graph-sized interval and repair many moved
vertex offsets. A retained all-edge map would violate Minima ownership, while
decoding that interval into a transient vector would make scratch graph-sized.
Neither is used. A true PMA with streaming stable redistribution remains an
unmeasured alternative; this experiment does not present a measurement against
it or claim it would lose overall.

## Implemented format

`PackedGraph` is an explicitly `repr(C)`, move-only `NyxusData` descriptor: one
Minima `Collection`, vertex/edge/revision counts, two scalar roots and heights,
reverse configuration, node high-water/live counts and a free-node head. No
retained edge cache or per-vertex record exists. Its own `CONTRACT` includes
Minima/collection policies and the shared graph-edge contract plus physical
encoding, order, mutation and pagination rules.

The collection owns aligned 64 KiB blocks. Its aligned 4 KiB nodes hold:

- A 24-byte header: little-endian `count:u32`, `level:u8`, three reserved bytes,
  `next:u64`, and `previous:u64`. Links are meaningful only for leaves.
- At level zero, up to 169 packed 24-byte records:
  `source:u64,target:u64,relation:u32,weight:u32`. Identity/order is numeric
  `(source,relation,target)` and excludes the weight.
- Above level zero, up to 127 32-byte records:
  `source:u64,target:u64,relation:u32,reserved:u32,child:u64`. Keys are exact
  child maxima. The children and directories remain in stable payload.
- Free nodes store the next free node in their first eight bytes;
  `u64::MAX` is the missing-node/link sentinel, never a key sentinel.

All field values, including zero weight and zero relation, are valid. Isolated
vertices cost no stable record. Small vertices share leaves: for example 80
one-edge vertices with exact reverse indexing need two leaf nodes in one owned
64 KiB block. A hub uses the same order and linked leaves; it has no separate
representation. Edges pay an additional eight-byte source compared with CSR.

The optional reverse tree is in the same Collection and stores the exact
`(target,relation,source,weight)` projection. Incoming public edges expose the
predecessor as `GraphEdge.target`. The single graph revision advances once per
successful logical change, including domain growth. Equal retry, missing
removal and equal domain growth are no-ops. Vertex growth is descriptor-only;
shrinking is rejected before writes.

## Algorithms and costs to measure

A point lookup reads each directory once and leaves its one selected leaf in
caller workspace. It binary-searches the loaded bytes without header rereads.
An ordinary weight replacement writes precisely four bytes per enabled tree;
an equal retry reads only the outgoing search path and writes nothing. No-op
handling does not perform an unnecessary reverse lookup.
The height depends on the whole graph's edge count, rather than one vertex's
degree. A low-degree vertex in a large graph therefore pays the global
directory descent; the per-adjacency candidates may do less lookup work there.

An overflowing node splits into balanced packed siblings; one root path may
split. A deletion below one-third occupancy merges with an adjacent sibling
when their contents fit, otherwise redistributes their records evenly. This
hysteresis avoids repeated one-record borrowing. Root collapse and a stable
free list recycle directories and leaves. Empty graphs release all owned
blocks. Nonempty graphs retain whole blocks up to their high-water mark, with
holes reused by later mutations; there is no background block compaction.

Point changes touch O(height) nodes in the worst case, plus at most one outside
leaf for repairing its previous link. They never scan/repack unrelated graph
intervals. This is a cache-aware B+ tree with packed pages and sibling-local
slack, rather than a PMA complexity result. Reverse maintenance applies the
same work to both trees. Baseline insert/remove write one occupied node prefix;
maxima changes can reread ancestors after descent. Those are explicit initial
optimization targets, preserved in the baseline before any edits.

Neighbors seek to `(vertex,relation,target)` and stream linked leaves. The
exclusive logical anchor can be absent from the graph or beyond the vertex
domain. Relation filters stop at their exact range. `has_more` inspects at most
the next matching edge. Pagination is weakly consistent; common derived
algorithms bind graph identity and revision. There is no raw offset cursor or
full graph scan behind neighbor lookup.

The normal paths use caller-owned 4096-byte workspace and a fixed descent
stack. Overflow adds one 4128-byte node image. Deletion rebalancing adds two
4096-byte node images, with the caller's workspace holding the sibling. Scratch
is independent of graph size and does not persist between calls. The fixed
16-level path is checked against the one-third minimum directory fanout: even
42^14 exceeds the u64 node-address space. Provider-root, dynamic node/count,
height and peer-link bounds remain checked. The IC supplies rollback; errors
after backend mutation require the host to abort, with no local undo journal.

## Validation status

Baseline sent to the single build owner with a frozen source receipt. Tests
include the shared mutable-graph oracle plus an independent `std::BTreeMap`
oracle, 12,000 mixed mutations, zero fields, no-op revisions, invalid argument
preflight, arbitrary anchors and zero-length pages, exact reverse pages,
22,000-edge three-level split/merge/root-collapse/node-reuse coverage, foreign
provider rejection, and provider-free Drop/reuse. Native provider reads/writes
and actual IC instructions/pages are distinct evidence; neither is claimed here
until the build owner reports it. The first six-test native run passed. A
generated-policy receipt audit initially raised a freshness concern; root
corrected it after the coordinator found its independent verifier used the
wrong NUL encoding and inspected shared output after a different candidate
overwrote it. No stale Cargo output was established. The coordinator then
captured and verified the baseline under the same target lease: all seven
candidate tests and the compiled-policy gate passed, source remained unchanged,
and native/source/generated/compiled policies matched `51f13cd6...`.

An initial review found the shared oracle test's returned `Result` needed
`.unwrap()` and the shared traffic matrix needed an explicit invocation. Those
test-only fixes are committed as `e7163e9d`; its candidate algorithm is unchanged
from `be25f05e`. The provider baseline is frozen there before optimizations.
No measurements have been invented from source inspection.

Root approved a separate sorted bulk constructor after the baseline freeze:
balanced leaves with approximately 25% initial slack, bottom-up stable
directories, and explicit caller-owned reverse permutation scratch. Common
matched population remains the identical scalar-upsert sequence; bulk
preparation/sorting and build are separate measured work. The bulk constructor
will not replace insertion, deletion or post-build mutation tests.

## Verified native baseline

Exact receipts, source archive and all five topology rows:
`playground/minima-graph-20261023/native-initial/pma-matrix/` (`summary.json`,
`test.log`, fingerprints and source archive). This is provider traffic, not IC
instruction or charged-page evidence. Constructor defaults and scalar population
are identical across candidate matrices. The common row named
`lookup-distant-32` executes 31 actual probes because stepping by 17 through
`0..512` yields 31 vertices; the coordinator was notified of that label issue.

The retained graph descriptor measured 392 bytes and caller workspace 4096.
That descriptor includes the first 16 Collection block references; beyond them
the engine's retained page directory adds 16-byte physical/generation records.
For the 24-block dense-ish graph that is eight extra records (128 logical
metadata bytes), plus retained vector capacity/allocator overhead not isolated
by this provider screen. Shared Root authority metadata is also outside the
descriptor's `size_of` row. These are not hidden stable edge maps.
With exact reverse indexing, the sparse 530-edge graph occupied one whole
64 KiB block; the skewed 1702-edge graph occupied three; dense-ish 16,426 edges
occupied 24. Nonempty high-water retention and source-per-edge overhead are
included in those block counts. The dense-ish bilateral payload therefore
occupied 1,572,864 stable bytes, about 95.8 bytes per logical edge; a bilateral
fixed16 CSR payload would use 32 edge bytes before its directories. Packed-page
slack, source tags and whole-block rounding are a material memory tradeoff.

| Sparse 530-edge baseline operation | Stable reads | Read bytes | Writes | Write bytes |
| --- | ---: | ---: | ---: | ---: |
| Scalar boundary insert | 6 | 24,576 | 4 | 5,176 |
| Equal retry | 2 | 8,192 | 0 | 0 |
| Weight replacement | 4 | 16,384 | 2 | 8 |
| Remove present | 6 | 24,576 | 4 | 5,128 |
| Remove absent | 1 | 4,096 | 0 | 0 |
| Vertex growth | 0 | 0 | 0 | 0 |

The dense-ish scalar-upsert build used 97,620 node reads (399,851,520 bytes) and
55,325 writes (101,811,612 bytes), including population and exact reverse work.
This exposes real repeated-call and prefix-copy amplification rather than
suggesting packed storage makes mutation cheap by itself.

## Optimization batch awaiting qualification

Source commit `7c80269d` retains the old child maximum and last-child flag in
each transient descent frame. The exclusive graph borrow proves those frames
remain valid above a changed subtree. Fence propagation directly writes its
20-byte key and stops at unchanged maxima or a non-last child, avoiding repeated
reads of already touched stable directory granules. Leaf edits near the front
retain one occupied-prefix write; later edits write the changed suffix and
four-byte count, while an end deletion writes count only. This can add a write
call to save copied bytes, so actual IC comparison is still needed. The
16-frame path grows from the baseline because it now carries the old maxima.

Source commit `50450b2e` adds:

```rust
PackedGraph::from_sorted(storage, vertices, reverse, entries,
                         reverse_order, workspace)
```

`entries` borrows strictly increasing `(u64, GraphEdge)` tuples in full-key
order. `reverse_order` is an exact-length caller-owned `usize` permutation when
reverse is enabled and empty otherwise. The constructor validates everything
before stable allocation, fills/sorts that permutation as explicit preparation,
then writes balanced leaves of at most 126 edges and balanced directories
bottom-up. The known balanced grouping determines every child maximum's input
index, so construction never rereads a stable node or keeps a directory-sized
heap key array. It starts a new graph at revision zero, preserves all weights,
and supports the same later mutations as `new`.

Test commits `367efc0e` and `3ec72916` add exact provider assertions for boundary
edits and tests at 126/127,169/170 and16,002/16,003 bulk boundaries, both reverse
modes, rejection before allocation/scratch changes, post-build deletion,
insertion, replacement, no-op and growth. A distinct 6000-edge `PACKED_BULK`
provider row reports input, caller reverse scratch and node workspace bytes;
it does not replace the shared scalar-upsert comparison. The optimized freeze
is `3ec72916`; native and actual IC qualification are pending the coordinator.
An independent integer-arithmetic screen also checked the balanced grouping's
maximum input offsets, monotonic boundaries and minimum occupancies for 1064
sizes, including eight successive fanout boundaries. This supports the layout
math; it is not a replacement for running the Rust constructor tests.

The optimized native run was then held by a separately reproduced Cargo
build-script freshness hole when switching worktrees whose watched input
mtimes are older than the cached output. Rust checksum freshness alone did not
force that build script. Root owns a source-token invalidation fix; the
coordinator requires source/generated/compiled policy equality under the lease
before releasing the candidate. This is distinct from the earlier audit-only
false alarm. No optimized algorithm failure has been reported.
