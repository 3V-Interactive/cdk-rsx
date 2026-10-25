# Mutable Minima segmented base + delta experiment — 2026-10-23

Candidate: `experiment/minima-graph-delta-20261023`, initial implementation commit
`c56861b3`, starting from the graph experiment's common contract and recursive
source-policy fixes. This is an experiment, not an accepted performance result.
The build coordinator owns native/Wasm compilation and source freezes.

## Primary research and exact adaptation

- [LLAMA, Macko et al., ICDE 2015 (Harvard author copy)](https://dash.harvard.edu/bitstreams/7312037d-8fdc-6bd4-e053-0100007fdf3b/download)
  separates a CSR-derived base snapshot from incremental adjacency fragments;
  its multiversioned vertex table directs access to those fragments. The
  [authors' implementation](https://github.com/goatdb/llama) also distinguishes
  writable-store and read-optimized benchmark modes. The adaptation here is
  only the packed-base/update separation. There are no snapshots, multiversioned
  arrays, historical readers or inherited benchmark claims.
- [LSMGraph, Yu et al., PACMMOD 2024, author preprint §4.2](https://arxiv.org/html/2411.06392v2)
  organizes updates and CSR data across levels, indexes their locations, and
  compacts segments rather than rewriting all stored data. Its discussion of
  very high degree vertices highlights a compaction-size problem. Here the
  adjacency is subdivided even within a vertex, so one hub cannot require an
  entire-adjacency consolidation. There is one fixed local update layer, no
  LSM levels, MemGraph, background concurrency or vertex version controller.
- [GraphOne, Kumar and Huang, FAST 2019 (author copy)](https://www2.seas.gwu.edu/~howie/publications/GraphOne-FAST19.pdf)
  combines an update-oriented edge list and an adjacency-oriented base, with
  versioned views separating ingestion from analytics. This supports studying
  ingestion and lookup together rather than measuring a frozen base alone.
  The candidate does not implement GraphOne's log, GraphView or dual versioning.

All code is independently authored. No upstream implementation code or graph
dependency was copied. Publication speedups are not evidence for this IC layout.

## Implemented representation

`src/graph/delta.rs` exports `DeltaGraph`, module `CONTRACT`, associated
`DeltaGraph::CONTRACT`, and the shared `GraphRead`/`GraphMut` implementations.

Two move-only Minima Collections own the graph. The root directory has one
16-byte outgoing/incoming pointer row per logical vertex. It grows separately
from the payload Collection, so adding vertices does not move existing roots or
edges. Fresh stable block bytes are zero; unassigned root rows need no writes.
Only the graph's own Collections, scalar pool metadata, and block authority
descriptors remain in Nyxus Data. No decoded edge/adjacency map is retained.

Payload pages are aligned 4 KiB nodes within exclusively owned aligned 64 KiB
blocks. Eight 512-byte adjacency segments share a page; 128 32-byte AVL branch
records share a directory page. Small vertices share graph-owned pages and
blocks. A populated graph ordinarily pays two 64 KiB Collection minima. An
empty graph with a nonempty vertex domain allocates only its root directory.

Each segment contains a 16-byte header, 27 sorted fixed16 GraphEdge base slots,
and four fixed16 update slots. Identity/order is `(relation,target)` and weight
does not affect it. Updates within a segment have distinct keys. An explicit
four-bit tombstone mask leaves zero and all other weight/vertex/label bits
available. Point lookup scans at most four updates and binary-searches at most
27 base records after exact AVL routing. No lookup scans an ever-growing log.

The AVL separator tree splits only an overflowing bounded segment; it never
copies a whole hub adjacency. A normal update writes one 16-byte update record
and one eight-byte header prefix. A fifth distinct update consolidates the
bounded segment into its base. Logical occupancy cannot exceed 27: an insertion
past that capacity splits the merged segment and repairs the AVL path. Split
scratch holds at most 32 GraphEdges. The maximum directory path is statically
bounded to 96 entries (u64-addressed AVL trees fit below this); traversal also
rejects a malformed deeper path.

Removing the final live edge removes that leaf and its parent branch, repairs
the AVL tree, and puts both slots on graph-private stable free lists. Later
allocations reuse them. Pool blocks stay owned until graph retirement: this
reclaims reusable slots, not the high-water 64 KiB allocation footprint. There
is no journal or returned-error rollback promise; backend mutation errors must
abort the actor message, whose rollback belongs to the IC.

## Logical and maintenance behavior

Insert, overwrite and delete use the shared edge identity and return the previous
weight. Equal retries and absent deletes perform no writes and do not advance
revision. Optional incoming adjacency is independently indexed and preflighted
against the outgoing previous value before either side changes. Incoming
`target` is the predecessor. One logical change advances revision once.

Neighbor pages merge a bounded segment locally and traverse exact ordered
successors, with exclusive logical anchors and optional relation filtering.
Arbitrary anchors are safe, including targets outside the vertex domain. Empty
output reports `has_more` accurately. Pagination is weakly consistent across
logical edits and cannot be treated as a snapshot.

`begin_compaction`/`compact_step` provide explicit bounded maintenance. A cursor
binds the CollectionId, logical revision, vertex and direction. Each step
examines at most its segment budget and merges at most 27 base plus four update
records per examined segment. Compaction changes no logical identity/revision
and no segment boundaries. Another logical edit or vertex growth invalidates
an older cursor before reads/writes. Equal replay leaves it valid. Budget zero
does no payload work. The cursor saves logical progress, not a raw stable offset.

The contract includes leaf/header/directory layout, encoding, ordering, reverse
policy and cursor interpretation, depending on Minima and Collections policies
plus the fixed16 GraphEdge contract. Compile-time assertions execute for fixed
widths, page divisibility and tombstone capacity. Runtime checks retain external
vertex/direction/provider bounds, live headers and path bounds.

## Tests and measurement status

`tests/graph_delta.rs` calls the independent shared std BTreeMap oracle screen:
769 vertices, path and hub edges, zero values, duplicates, labelled identities,
no-op revisions, incoming equality, anchored paging, 2,048 mixed mutations,
vertex growth, foreign providers and Drop/reuse. Delta-specific tests add:

- Exact normal update traffic, repeated overwrite of one update slot, the fifth
  distinct update's bounded consolidation, tombstone resurrection at weights
  zero and u32::MAX, and write-free logical no-ops.
- One-segment compaction budgets, one 512-byte read per examined segment,
  revision/identity preservation, foreign/stale cursors and replay validity.
- Four rounds of permuted 1,024-edge hub insertion/removal, both AVL rotation
  directions, exact reverse state and allocation-free reuse after the first
  high-water population.
- Empty output, arbitrary anchors, append growth within/across root blocks, and
  invalid arguments rejected before provider mutation.

The coordinator compiled `c56861b3` and all five initial tests passed, with source
unchanged throughout the run. Evidence is in
[`native-initial/delta/test.log`](native-initial/delta/test.log), its
[`before.json` source receipt](native-initial/delta/before.json), and
[`summary.json`](native-initial/delta/summary.json). The module SHA-256 in that
receipt is `0b42039caa1387a69966934c5af83e41fee0e86f59d3e5ec5879176e049b1bbe`.
The independently reconstructed recursive Collections source policy matched.

Measured native one-segment outgoing overwrite without reverse:
two reads / 520 bytes (eight-byte root + 512-byte segment), two writes / 24 bytes
(16-byte update + eight-byte header), zero grows, two graph-owned blocks and a
720-byte retained `DeltaGraph` descriptor. These are physical provider traffic
and native target size, not IC instruction/page-fee evidence.

Test-only commit `c196d705` adds the shared matched five-topology traffic matrix
without changing the algorithm. The coordinator archived all 50 rows with six
passing candidate tests, the compiled policy test, unchanged source, and matching
independent/generated/compiled recursive source policies in
[`native-initial/delta-matrix/`](native-initial/delta-matrix/). The historical row
label `lookup-distant-32` contains 31 actual probes.

Selected initial native rows (reverse index enabled throughout):

| Topology / operation | Reads | Read bytes | Writes | Write bytes | Graph blocks |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sparse / build 530 edges | 1,099 | 28,448 | 2,120 | 531,856 | 9 |
| Skewed / build 1,702 edges | 11,610 | 1,433,184 | 7,117 | 769,144 | 10 |
| Skewed / hub outgoing scan | 114 | 21,360 | 0 | 0 | 10 |
| Dense-ish / build 16,426 edges | 68,918 | 16,695,328 | 62,566 | 4,887,056 | 18 |
| Dense-ish / hub outgoing scan | 5 | 1,096 | 0 | 0 | 18 |
| Every topology / new-vertex weight replace | 4 | 1,040 | 4 | 48 | unchanged |
| Every topology / append 17 vertices | 0 | 0 | 0 | 0 | unchanged |

The skewed hub scan touches 38 distinct 4 KiB granules in 114 reads; directory
rereads are a concrete optimization target. Sparse memory usage is a concrete
negative result: 512 vertices / 530 logical edges take nine 64 KiB blocks with
reverse, because low-degree vertices still occupy segment slots.

Actual wasm64 instructions/page charges, populated KEEP and trap rollback remain
pending. There are currently no qualified IC performance or lifecycle claims.

## First bounded-path optimization

Commit `8ade22ee` preserves both baseline commits and is frozen for coordinated
matched native/IC measurements. It also includes root-owned common explicit
`repr` and module-wiring changes requested by the parent. Algorithm changes:

- The transient path retains decoded branch records, so ordered successors and
  AVL repair do not reread their already visited parent records.
- Repair stops once a subtree keeps its pointer and height; higher ancestors
  need no writes or reads.
- Scalar edge lookup keeps no path. A clean segment base skips sorting during
  bounded materialization.

The maximum path is now 3,848 bytes (96 40-byte frames plus length), statically
checked to fit one node; a merge array is 512 bytes. Only occupied frames are
initialized through a private checked push/pop abstraction. `MaybeUninit` is
never retained, and pop reads only the initialized prefix; Copy frames own no
resources. A private unused alignment bit records path direction, while stable
pointers keep their original format. Two reverse-preflight paths can need up to
7,696 bytes plus two 512-byte leaf copies, merge scratch and ordinary call stack.
These are source-level scratch bounds, not a measured maximum stack-frame size.
They may affect whole-call page fees, and fewer provider calls alone cannot
qualify them. No persistent adjacency cache or new stable format is introduced.

A seventh native test injects failure at each of the four outgoing/incoming
preflight reads of a single-edge overwrite. It verifies zero provider writes and
unchanged graph state; it does not promise rollback after a mutation has begun.

## Tradeoffs and rejection criteria

This candidate deliberately bounds local write/read amplification. It gives up
global CSR contiguity, historical snapshots, multilevel ingestion and full
packing after deletions. A low-degree populated vertex occupies a 512-byte
segment, which is substantially more than its edge bytes. Split segments can
remain half full, and deleting many edges does not merge partially occupied
neighbors. These are material space costs, not a compressed-CSR claim.

Every leaf is fetched once as one 512-byte span, including header/base/updates.
Still, several segments or 32-byte directory reads sharing one 4 KiB granule
can lose direct first-read eligibility within an execution. Smaller copied
bytes alone do not prove a win: actual metering may favor full-node batching or
the degree-aware pages candidate. Reverse maintenance, sorting local pages,
allocator setup, full block minima and temporary stack/workspace costs must all
remain in comparisons. If the hypothesis loses on relevant workloads, retain
the failure evidence and choose the measured winner.
