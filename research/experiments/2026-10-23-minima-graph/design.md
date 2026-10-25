# Minima relationship graphs: design and experiment plan

This experiment compares mutable exact graph layouts over Minima, plus a compact
frozen reference. Its purpose is relationship queries over record IDs without
loading record bodies. It is not a replacement for record maps, nor the existing
probabilistic ExternalGraphSketch. Conclusions require measured IC executions;
CPU graph-paper throughput is a source of hypotheses rather than qualification.

## Logical model

A directed edge has source and target u64 vertex IDs, a u32 relation and a u32
weight. Identity is (source, relation, target); upsert replaces its weight. Zero is
a legal ID, relation and weight. Outgoing and optional incoming indexes answer
exact queries, sorted by (relation, target). The vertex domain grows without
renumbering existing IDs. Removing an edge does not remove its endpoint records.

Vertex IDs are logical IDs in this graph, not physical map addresses. A record
owner can map them to its stable application key or to a generation-checked
SlotArena handle. The record owner checks that handle when loading the record.
The graph checks its own domain, owner and bounds; it does not prove that a
record in another module still exists. Applications must not reuse record IDs
while old relationships remain. Module memory privacy remains unchanged.

Each graph owns stable payload through Minima Collection authority. Many
vertices share graph-owned 4KiB nodes and exclusive64KiB blocks. Retained Nyxus
Data holds the compact descriptor, not a second in-heap copy of all edges. The
common GraphRead surface permits algorithms to compare layouts without dynamic
plugin loading or Store objects for individual vertices. All persistent
representation and interpretation inputs participate in root admission.

## Competing layouts

- **Packed global adjacency:** sort records by (source, relation, target), share
  leaves across vertices and rebalance locally. PCSR inspires spare capacity;
  a page-tree adaptation avoids a monolithic packed-array rewrite. Source IDs
  increase per-edge width, but isolated vertices need no payload entries.
- **Degree-aware adjacency:** a small vertex entry holds very small lists;
  shared slab slots handle medium degree and tree pages handle hubs. It trades
  a separate directory lookup and representation transitions for narrower
  edges and degree-sensitive storage.
- **Bounded base and changes:** sorted small segments keep a compact base and
  bounded unique updates/tombstones. Consolidation is local, with explicit
  bounded maintenance rather than unbounded log scans or global rebuilds.
- **Frozen CSR/CSC:** contiguous sorted edges and vertex offsets provide the
  read-oriented reference. Rebuilding a dataset is explicit; it does not count
  as support for incremental mutation.

These are engineering adaptations, not claims to reproduce the papers' complete
concurrency, MVCC, NUMA or asymptotic designs. The IC already supplies message
rollback. No candidate needs another transaction journal.

## Reads, changes and algorithms

Untouched4KiB stable source granules can use the direct PageMap copy helper.
A second read overlapping such a granule can select the mapped path, whose
native64KiB access fee is paid once per execution, not once per read. Copy,
API, scratch and computation costs remain. Each call/callback starts fresh.
A header read followed by a payload read can therefore cost more than reading
and searching one complete node. Narrow reads still win when their granules
remain untouched. Both scalar and grouped queries must be measured.

Neighbor pagination uses logical exclusive keys, with weak consistency if the
graph changes between calls. Exact resumable traversal instead binds both the
CollectionId and revision; changed graphs invalidate its cursor. Exhausting a
work/frontier/visited budget is inconclusive, never evidence of nonreachability.
Persistent cursors must use admitted Nyxus carriers; temporary caller workspace
and memory guards never survive an await or become retained Data fields.

Streaming intersections preserve relation identity and both weights. A relation
filter makes target-only relationship comparisons well-defined. Reachability
filters such as GRAIL need an SCC condensation and version-matched labels;
negative proofs may skip traversal, while possible reachability needs exact
search. Two-hop indexes can answer exactly but may grow substantially. Neither
index is a justification for returning stale results after a graph mutation.

## Qualification and selection

Use an independent exact graph oracle and identical labelled/weighted datasets:
sparse, skewed hubs, dense-ish neighborhoods, paths, cycles and disconnected
vertices. Compare read-only, mutating and mixed sequences; count directory,
reverse-index, sorting, frontier and maintenance work. Measure first/distant
calls and repeated/grouped work separately. Preserve all rejected experiments.

Native provider reads/writes and bytes explain mechanisms; complete actual
wasm64 calls select winners. New retained representations require populated
KEEP and trap-rollback checks. Policy hashing must recurse into graph submodules;
a top-level-only source digest would omit their interpretation. Keep source,
artifact, server and workload identities with dated evidence. Do not attribute
unchanged RRT controls to unrelated collection experiments.

## Primary sources

[PCSR, Wheatman and Xu](https://people.csail.mit.edu/hjxu/papers/pcsr.pdf)
uses spare array capacity for mutable adjacency; its
[public implementation](https://github.com/wheatman/Packed-Compressed-Sparse-Row)
links later hierarchical designs. [LiveGraph](https://www.vldb.org/pvldb/vol13/p1020-zhu.pdf)
explains why sequential adjacency scans matter and how a mutable edge log can
preserve them. [LLAMA](https://dash.harvard.edu/bitstreams/7312037d-8fdc-6bd4-e053-0100007fdf3b/download)
explores mutable CSR snapshots. [GRAIL](https://www.cs.rpi.edu/~zaki/PaperDir/VLDBJ12.pdf)
provides interval-based nonreachability pruning. Agent research records identify
which ideas are actually implemented, modified, deferred or rejected.
