# Degree-aware Minima graph — 2026-10-23

Implementation worktree: `playground/minima-graph-20261023/pages`, branch
`experiment/minima-graph-pages-20261023`, initially based on `539a8cc4` with the
root's shared graph contract, recursive source-policy and oracle fixes applied.
Owner files: `src/graph/pages.rs` and `tests/graph_pages.rs` in
`ver1/crates/cdk-rsx-collections-minima`. No runtime/engine changes belong to this
candidate. Native/Wasm builds and IC measurements are coordinated by
`graph_measure_ic`; this implementation worktree does not build independently.

## Primary research and adaptation

* [STINGER, Ediger et al., HPEC 2012](https://davidbader.net/publication/2012-emrb/2012-emrb.pdf),
  section II, uses per-vertex linked edge blocks and highlights skewed degrees.
  Borrowed idea: blocked, vertex-local adjacency with dynamic allocation. A
  linear chain alone was rejected here because an exact arbitrary hub lookup or
  sorted insertion would scan all preceding blocks. This candidate uses a page
  tree above large sorted lists, without STINGER's timestamps, edge-type arrays,
  atomics or parallel execution. Paper/source provenance is also available at
  [the author's publication page](https://davidbader.net/publication/2012-emrb/).
* [LiveGraph, Zhu et al., PVLDB 2020](https://www.vldb.org/pvldb/vol13/p1020-zhu.pdf),
  section 6, fits transaction edge logs to power-of-two blocks starting at 64 B,
  and recycles them through size-class free lists. Borrowed idea: small-degree
  allocation classes and recycling. Here the first edge instead fits in its
  stable directory entry; subsequent sorted edges use shared 64–2048 B slabs,
  and growth beyond 128 edges promotes to 4 KiB tree pages. There are no TEL
  append logs, MVCC entries, WAL, epochs or recovery replays. The official
  [LiveGraph implementation](https://github.com/thu-pacman/LiveGraph) was checked
  for provenance; no source was copied.
* [GraphOne, Kumar and Huang, FAST 2019](https://www.usenix.org/conference/fast19/presentation/kumar)
  and its [official implementation](https://github.com/the-data-lab/GraphOne)
  combine edge-stream and adjacency representations with versioned views.
  That is useful for concurrent analytical streams, but duplicating an unbounded
  input log and adjacency view is a poor fit for this exact synchronous mutation
  contract. This candidate stores one authoritative outgoing representation and
  optionally one exact incoming index, with revision checks for derived work.
* [Bayer and McCreight, Acta Informatica 1972](https://link.springer.com/article/10.1007/BF00288683)
  motivate bounded page search and local split/merge propagation. This is an
  upper-fence B+tree adaptation, not the paper's literal B-tree format or its
  50% occupancy guarantee. Leaves have 254 fixed16 B edges, branches 203
  `(maximum relation/target, child)` records of 20 B. Local under-quarter merges
  and root collapse avoid retaining chains of empty nodes. A sibling that does
  not fit is left separate; no claim of strict half occupancy is made.

These are independently authored adaptations. No concurrency mechanism or
performance result from those systems is claimed for Minima/IC.

## Physical and logical design

One move-only Minima `Collection` owns every whole aligned64 KiB stable block.
All directory, slab and tree pages occupy aligned4 KiB node positions in those
blocks. No per-vertex Collection or Store module exists. The retained
`PagedGraph` contains the Collection authority, logical counts/revision, two
radix roots/heights, one page free-list head and six scalar slab triples. It
retains no edge/directory map, transient `Vec`, provider, guard or workspace.
`NyxusData` documents this closure. `CONTRACT` includes Minima, recursive
Collections source admission, GraphEdge and explicit layout semantics.

The outgoing and incoming directories have separate roots in the same
Collection. A leaf packs 128 complete32 B vertex entries; internal radix pages
pack512 child handles. Roots grow only when a materialized vertex needs a higher
prefix. Empty logical vertices have no payload. Appending the dense domain
changes only `vertex_count` and revision; no address depends on the current
vertex count. This also admits sparse materialization near `u64::MAX` without
allocating a dense prefix.

Each vertex entry stores `(root:u64, degree:u64, inline:GraphEdge16)`. Root0
selects zero or one inline edge. Nonzero low tags1–6 select64,128,256,512,1024 or
2048 B slab slots; tag7 selects a page tree. Slot lists use private logical byte
addresses; radix child handles use one-based node positions. Every live tree
node has32 B of header: kind, count, next and previous leaf addresses. Branch
records store exact current upper fences, ordered numerically by relation then
target. Edge weights never affect identity/order; relation0 and weight0 are
ordinary values. Every edge is exactly16 B outside of directory/tree metadata.

At degree129, a slab promotes to a sorted tree leaf. At degree96 after deletion,
a tree demotes to a slab using a fixed96-edge array. Slab shrink at quarter-full
boundaries provides hysteresis. Mutation shifts at most one page, locally splits
or merges a page per tree level, and updates only changed ancestor maxima.
Neighbor pagination descends once from the logical exclusive key, then follows
sorted leaf links. Relation-filtered queries start directly at that relation's
lower bound; arbitrary and oversized anchors remain safe.

All edges and reverse entries change synchronously through graph methods.
Equal-weight upsert and absent delete leave both revision and bytes unchanged.
Growing to the same vertex count is also a no-op; shrinking rejects. Known
argument/count/revision failures precede writes. Provider failures and detected
corruption during mutation require host abort/IC trap; returned errors do not
provide a native undo transaction. No journal or compatibility reader is added.

## Bounded scratch, costs and limits

Queries and ordinary mutations use caller-owned4 KiB workspace and a fixed
64-entry path (16 B/entry). Splits retain only one extra20 B record and a32 B
header; sibling merge reuses free capacity in the same workspace. Demotion adds
1536 B for96 edges. Postorder retirement uses at most64 small recursive frames
and reads only the bounded demoted adjacency. It does not scan other vertices.

Point work is one32 B directory read plus up to seven direct8 B radix pointer
reads, then either inline, one at-most2048 B slab fetch, or one4 KiB fetch per
adjacency tree level. Weight replacement writes just4 B for payload-backed
edges; insertion/deletion also updates the32 B vertex entry. Exact reverse
maintenance pays the corresponding incoming path. Crossing an allocation
boundary includes whole64 KiB initialized block allocation/provider costs.

Sparse high IDs can need several mostly empty radix pages. Dense degree-one
graphs use32 B/vertex/direction, which is deliberately larger than their16 B
edge alone but avoids an edge-page allocation and fetch. Root/directory accesses
and caller path initialization may dominate very small graphs. Small-slot pages
remain assigned to their size class, and all physical blocks stay owned until
graph retirement; this candidate reuses high-water capacity rather than
returning wholly empty slab pages or partial blocks. Tree merging has no strict
50% occupancy guarantee. These are tradeoffs to measure, not universal wins.

At IC, a first untouched4 KiB stable read can take the direct helper path. A
second read on that granule can incur mapping/page fees. Narrow metadata reads
therefore do not automatically establish lower complete-call instructions.
Native provider byte traffic is an algorithmic screen; IC results must report
full fresh-call overhead and page fees, plus batched operation behavior.

## Validation and measurement ledger

Initial code is test-ready, not yet qualified. Authored tests include the shared
independent BTreeMap oracle with reverse/no-op/growth checks, degree-one packing,
full-width sparse IDs, every slab/promotion boundary, arbitrary/exhausted
pagination anchors, zero-length output, exact reverse through promotion and
demotion, page reuse, and a30000-edge hub that forces a three-level tree before
permuted deletion through branch merges, root collapse and demotion. The hub
test screens bounded provider traffic and4 B weight replacement. A build owner
must run them; expected traffic counts are assertions, not measurements until
that run succeeds.

No IC instruction, KEEP or update-trap rollback qualification is claimed yet.
The shared fixture owns those checks. Preserve native baseline traffic and exact
source/artifact identities before later optimization. Record rejected attempts
and regressions here instead of replacing the initial hypothesis silently.

Initial source/tests were committed as `078996aa`; `33468a36` adds the shared
`traffic_matrix("paged", PagedGraph::new)` test. Root snapshotted that candidate
in integration commit `bee71f0f` for a separate initial IC artifact. The delta
implementation author independently reviewed page splits/fences, deletion,
slabs, radix growth and reverse maintenance and reported no concrete blocker.
This author separately reviewed the page-packed global tree's split and sibling
redistribution paths for root; no concrete blocker was found. Reviews are not
test or IC qualification.

Pending experiment after the initial native archive: query search currently
returns a cursor carrying a zero-initialized1024 B path even for inline and slab
lookups. Lend a path only to mutating search and return a small cursor for reads.
Provider traffic should remain identical, so only matched actual IC runs can
establish the instruction/page benefit. A shorter path bound is not currently
proved: quarter merges without redistribution do not establish the classic
B-tree minimum occupancy condition. Retain the conservative bound instead of
claiming a logarithmic-current-degree proof that this deletion policy lacks.

The coordinated initial matrix passed all7 candidate tests and the compiled
policy test for candidate `33468a36`, at exact test snapshot `83cb6de3` (which adds
the shared compiled-policy test without changing this candidate's implementation).
Evidence is in `native-initial/pages-matrix/`, with
50 provider traffic rows, exact source archive, fingerprints and independent /
generated / compiled source-policy agreement (`33480875…`). The descriptor is
544 B. Representative measured native observations: sparse build530 edges in
one64 KiB block, distant lookup sequence64 reads /1336 B (the historical operation
name says32 but performs31 matched probes), and the30000-edge hub point query
one32 B directory record plus three4096 B tree pages. A hub weight update wrote
4 B. These remain native traffic results, not IC instruction claims.

After baseline release, `5139fcaf` applies root's explicit key/direction repr
patch. `94feb0f7` makes the explicit64-level path boundary consistent: preflight
anticipated root growth, permit retirement of a leaf at that depth, and permit
the final root-collapse check. `7ea21d2d` is the query experiment: it supplies a zero-length
path to a const-generic search specialization, while mutations lend one fixed
64-entry path reused for outgoing and incoming searches. It changes no stable
representation and should change no provider traffic. Candidate validation and
actual IC comparison remain pending.

Root approved two further separately committed experiments while the build
queue was held for a common Cargo freshness repair. `220dabaf` packs each
transient Path into one8 B word, preserving the64-frame height limit and reducing
mutation path scratch1024→512 B. Proof: every saved tree address passed the
existing4 KiB alignment check, leaving12 zero bits; the branch index needs8 bits
because fanout is203; every use of the old saved count was exactly `len >= 2`
(sibling existence) or `len == 203` (height preflight), encoded in bits8 and9.
The high address bits are unchanged. Compile-time geometry assertions execute;
a private unit test checks every valid count/index pair at five addresses,
including the highest aligned `u64` address. The coordinator must run that
`--lib graph::pages::tests` test in addition to integration tests.

`ca48ea42` changes degree-one weight replacement from a full32 B directory
write to the saved entry address+28, writing its4 B weight only. It changes no
root, count or key and needs no new read. An integration assertion checks two4 B
writes with reverse enabled and verifies the incoming weight. Native matrix
expectation: five weight-replace rows change64→8 write bytes, while the remaining
45 rows remain identical. The path-only `7ea21d2d` source remains in git for an
independent snapshot; `ca48ea42` is the current frozen candidate. No actual IC
benefit or validation of these follow-ups is claimed before coordinated runs.
