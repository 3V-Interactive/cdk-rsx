# Frozen reference and exact shared algorithms — 2026-10-23

Implementation branch: `experiment/minima-graph-algorithms-20261023`, worktree
`playground/minima-graph-20261023/algorithms`. Initial assigned source was
`539a8cc4`; root supplied later common-contract/test-support commits. The build
coordinator owns native/Wasm target leases and qualification. These notes do not
claim IC results from an unqualified binary.

## Primary sources and decisions

The [Apache GraphAr format specification](https://graphar.apache.org/docs/specification/format/)
describes contiguous source/destination adjacency plus vertex offsets as CSR/CSC.
The reference uses that general organization, with Minima's fixed 16-byte edges,
one owner and node-aligned arrays. It does not implement GraphAr YAML, Parquet,
Arrow chunks, property groups or its interchange format. A frozen reference is
useful because it removes update maintenance from lookup/scan comparisons while
keeping the same logical graph.

The [GraphBLAS C specification, appendix B.1](https://graphblas.org/docs/GraphBLAS_API_C_v1.2.0.pdf)
expresses BFS as successive sparse frontier expansion. This implementation is
ordinary FIFO BFS over `GraphRead`, with exact visited membership, rather than a
GraphBLAS library or sparse-matrix runtime. The same relation-filtered traversal
works on every mutable layout. Edge weights are preserved by the graph but do
not affect shortest unweighted path distance. A valid reflexive query is distance
zero; invalid source/target IDs reject first.

The original [GRAIL paper, VLDB 2010](https://www.cs.rpi.edu/~zaki/PaperDir/VLDB10.pdf)
works over a graph condensed into its SCC DAG. Multiple randomized min/post
interval labels reject impossible pairs; containment alone can have false
positives and requires graph search. The [2012 journal extension](https://www.cs.rpi.edu/~zaki/PaperDir/VLDBJ12.pdf)
discusses positive cuts and other refinements, but does not make arbitrary
containment an exact positive certificate. GRAIL has not been implemented here.
It is a credible next negative filter after SCC construction, full construction
scratch, label reads and graph revision binding have their own measured budget.
Adding a label array without these pieces would misrepresent the paper.

The original [Cohen–Halperin–Kaplan–Zwick two-hop paper, SODA 2002](https://web.cs.ucla.edu/~ehalperin/cozygene/publications/papers/labels.pdf)
builds per-vertex labels from path covers, so an outgoing/incoming label
intersection can answer reachability. Finding minimum covers is NP-hard; the
paper provides an approximation and shows graph families with large label
requirements. This candidate does not build two-hop labels. Calling an
intersection of ordinary adjacency lists a two-hop reachability index would be
incorrect: it only detects a shared neighbor under the requested directions.
The current intersection is useful on its own and provides a controlled kernel
for a future independently validated label layout.

[DAGGER, authors' 2013 preprint](https://arxiv.org/pdf/1301.0977)
addresses dynamic SCC and interval-label maintenance. A local insertion can
merge SCCs; a deletion can split one, so the maintenance problem is larger than
editing one label. For this candidate, every cursor binds exact collection
identity, revision and vertex count, and rejects changed state before advancing.
This is conservative invalidation, not a claim to implement DAGGER. Even a
weight-only revision invalidates traversal, although reachability itself would
be unchanged. Correctness comes before a more selective dependency proof.

## Implemented storage and API

`graph/csr.rs` owns `FrozenGraph`. `build` sorts finite caller input by
`(source,relation,target)` and rejects duplicate identities before stable
allocation, including equal-weight duplicates. `from_sorted` checks strict
ordering. Source/target bounds and capacity arithmetic reject before mutation.
Outgoing offsets, outgoing edges, optional incoming offsets and incoming edges
share a single Minima collection. Node padding separates arrays; small vertices
share stable pages. No vertex has its own 64 KiB collection. Edgeless graphs have
implicit zero offsets and no stable blocks, including a large empty domain.

Reverse construction swaps source/target in the owned temporary input and sorts
it in place. Thus construction does not retain a separate edge map or an extra
full reverse-edge vector. Build sorting, offset construction, reverse sorting
and initialized-block costs belong in complete build measurements. `build` is
not a resumable ingestion API.

Lookup fetches adjacent vertex offsets together, then searches full 4 KiB edge
nodes and performs comparisons in the borrowed node. Scans fetch whole edge
nodes rather than one provider read for each edge. Unanchored scans fetch each
occupied edge node once. An anchored search can touch pages which the subsequent
scan later touches again; no claim is made that a binary-search-plus-scan query
reads every source page once. The selected final search node is reused. Empty
output still reports exact `has_more`, using one qualifying lookahead. Anchors
are logical, exclusive and arbitrary; they are not unchecked raw offsets.

`graph/algorithms.rs` owns exact shared `BfsCursor` and `IntersectionCursor`.
Both accept `GraphRead + ?Sized`, so the fixture can use trait objects. Both
validate exact identity/revision/domain before continuation, including terminal
and zero-budget fast paths. Provider validation is retained for those paths.
Saved presence and direction use explicit bool flags and plain values. Public
`Option` and `Direction` arguments are transient; neither is saved as a native
enum in a cursor. `BfsLimits` and stream/cursor records use explicit C layouts.

The BFS cursor owns two `std::Vec<_, Nyxus>` buffers and an inline 256-edge batch.
There is no retained Global `std::Vec`. Its exact visited table is initialized
to a power-of-two capacity of at least twice the effective visited reserve; empty table slots use
`u64::MAX`, which cannot be a valid dense-domain vertex ID. Every collision probe
consumes work and can pause at that probe. Queue rows remain until drop, bounded
by `max_visited`, avoiding repeated FIFO-prefix copies. The admitted upper bound
is 1,048,576 visited vertices. Candidate `87603136` clamps reserve capacity to
`min(vertex_count,max_visited)`, since exact membership permits each valid vertex
to enqueue once. Caller limits keep their original meaning. Initialization costs
O(min(vertex_count,max_visited)) and must be measured with resume. Retained element
bytes are at most `48*min(vertex_count,max_visited) + 4096`, before descriptors
and allocator rounding.

`max_frontier` includes the active vertex as well as pending queue entries. This
definition is intentional: capacity one cannot traverse beyond the current
vertex unless its edge reaches the target directly. The cursor returns
`Inconclusive` at visited/frontier limits and preserves the exact pending edge;
it never returns false `Unreachable`. Restart with larger admitted limits if
needed. A completed queue is the only negative certificate.

Per-call budgets bound state/probe work, fresh returned neighbor records and
neighbor API calls. They are not IC instruction or physical-page budgets. A
neighbor API call can seek through the layout's directory and may inspect a
qualifying lookahead record. Tiny batches can increase page rereads, so the
ordinary batch is 256 edges and the cursor preserves partially consumed batches
across calls/KEEP. No workspace, provider, loan or callback survives a call.

Intersections merge identities `(relation,target)` and return both weights.
For an explicit relation this is the ordinary shared-target intersection.
Without a relation filter, two equal target IDs under different labels do not
match. Caller output and `max_results` bound emitted records. Empty output/zero
result budget returns inconclusive without neighbor I/O. The two inline edge
batches survive resumptions, and completed streams provide the only empty-set
certificate.

## Rejected or deferred alternatives

* A global transient cursor is convenient for native tests but unsafe to mark
  `NyxusData` or carry through KEEP. Retained vectors now select Nyxus explicitly.
* A dense visited bitset would initialize space proportional to all graph
  vertices even for a tiny search over a huge domain. The bounded exact table
  uses space proportional to admitted visited capacity instead. Hash collisions
  never change answers or hide unbounded probing behind a single work unit.
* Storing only raw neighbor offsets would be compact but unsafe across arbitrary
  graph implementations or mutations. Saved owned batches plus logical anchors
  preserve the shared contract.
* Scalar `neighbors_into(..., output_len=1)` for every edge would be correct but
  could repeatedly fetch the same stable node. Batching is part of this candidate.
* GRAIL, SCC condensation, positive cuts, full transitive closure and two-hop
  construction are deferred, rather than being represented by incomplete labels.
* Direction-optimizing pull BFS and batched/multi-source GraphBLAS-style kernels
  need their own workloads and costs. No universal advantage is inferred here.

## Validation and remaining scope

`tests/graph_algorithms.rs` independently checks weighted labelled forward and
reverse paging, arbitrary anchors, constructor rejections, zero/empty behavior,
provider/domain validation, exact tiny-budget BFS against a standard FIFO
oracle, cycles/disconnected graphs, visited/frontier stops, batch preservation,
intersection against sorted exact maps and identity/revision invalidation. A
counted-provider assertion requires a 1,024-edge unanchored scan to use a single
16-byte offset-pair request plus four 4 KiB edge-node requests.

Initial frozen commit `1173bb23` passed all nine native integration tests through
the shared coordinator ([summary](native-initial/algorithms/summary.json),
[test log](native-initial/algorithms/test.log)). The independently calculated recursive source policy
matched generated `COLLECTIONS_POLICY` (prefix `acdcc161`); changing a nested
source in memory changed the digest ([policy audit](native-initial/algorithms/source-policy-verification.json)).
The source archive and generated source policy are retained beside that audit.
This initial freeze remains in git.

Follow-up `87603136` implements the domain-clamped reserve and adds a tenth test;
`9a82eca4` corrects its bound documentation:
on three vertices, default caller capacity 65,536 and exact capacity three must
have equal scratch and equal complete BFS progress, and scratch must be at most
4,240 element bytes. The tenth test is authored but not yet executed at this
note update. Baseline allocation was approximately 2 MiB despite the three-node
domain; no elapsed-time/IC-instruction saving is claimed from the byte argument.

The actual actor's native Memory catalog gate then rejected saved native enums:
the initial cursor retained `Option<RelationId>`, `Option<EdgeKey>` and public
`Direction`. This was not exposed by the nine trait/behavior tests. This failed
candidate remains in git and does not have a Wasm/KEEP qualification. Adding
`repr(u8)` alone would not be a complete fix: the ABI recipe also requires a
certified `Tagged` enum. Candidate `56f9a747` instead removes native enums from
saved cursors entirely, using explicit bool+value fields, and gives `BfsLimits`
an explicit C layout. The public API and logical semantics are unchanged.

The coordinator's populated native fixture Memory catalog and runtime test pass
after `56f9a747` ([catalog build](native-fixture-v2.log),
[runtime test](native-fixture-test.log)). Both cursor physical constexpr gates
pass. The fixture binds all four actual graph owners and exercises labelled
queries, relation-filtered BFS and intersections. This establishes the actor's
native physical admission and behavior, not actual populated KEEP.

The full integration's compiled policy regression gate exposed a separate
build-script source freshness failure. Root is fixing source-token invalidation;
no failing compiled-policy result is treated as qualified. Comparable traffic
totals and IC KEEP/trap/stale checks remain pending that toolchain correction.
No result from a failed catalog gate or stale build is represented as a
successful upgrade measurement.
