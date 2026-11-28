# Exact relationship graphs

Graphs connect logical record IDs through directed, labelled, weighted edges.
They support questions such as who follows an account, which items depend on a
component, and which records share a relationship. Record bodies stay with their
owners. Exact adjacency is separate from Minima's approximate cutset sampler.

Use [conventions](../../cdk-rsx-store/docs/authoring.md) for private module ownership,
[collections](../../cdk-rsx-collections/docs/guide.md) for retained carriers, [Minima](../../cdk-rsx-collections-minima/docs/guide.md) for its
stable provider, and [upgrades](../../cdk-rsx-store/docs/upgrades.md) for admission and conversion.
Choose a layout for the required mutation, traversal and storage contract;
[benchmarks](../../../../docs/benchmarks.md) explains how to compare complete operation costs.

## Edge and record identity

Vertices are dense logical `u64` IDs in `[0, vertex_count)`. Each edge has
`target: u64`, `relation: u32` and `weight: u32`, occupying 16 bytes in Minima's
fixed encoding and in the native edge record. The source is a method argument.
Edge identity is `(source, relation, target)`; neighbors sort by
`(relation, target)`. Weight is replaceable payload. Zero values and self edges
are valid. The same endpoints under different relations are distinct edges.

`upsert` and `remove` return the previous weight. Equal upserts, absent removals
and equal vertex counts leave revision unchanged. Mutable graphs append vertex
IDs through `grow_vertices`; shrinking or silently reusing IDs is unsupported.
An optional exact reverse index returns predecessors in `GraphEdge.target`.
Enabling it costs an additional stored projection and mutation work.

Use one graph-ID namespace across the record types participating in a graph:
account 42 and product 42 need different graph IDs. An application-owned mapping
resolves each graph ID to a typed record key or a generation-checked handle.
Check the generation and record's existence when loading it. Graph membership
does not enforce foreign keys, and a Minima `CollectionId` identifies the graph
owner rather than the external record. Record deletion and edge cleanup remain
application operations, which may require bounded progress.

## Storage and ownership

| Collection | Placement and representation |
| --- | --- |
| Minima `PackedGraph` | One stable collection packs a global ordered B+ tree; small vertices share leaves. It stores a source ID with each edge. |
| Minima `PagedGraph` | Stable sparse directories hold one edge inline, then shared size-class slabs and per-adjacency trees as degree grows. |
| Minima `DeltaGraph` | Stable dense vertex-root rows point to bounded base/delta segments and AVL separators. Local consolidation preserves logical revision. |
| Minima `FrozenGraph` | Immutable CSR with optional CSC: stable offset arrays and sorted edges, built from finite input. Changing edges requires a replacement. |
| `NyxusGraph` | Native retained directories own flat sorted buffers for small neighborhoods and indexed leaf buffers for hubs. Ordinary borrow lifetimes govern access. |

The [collection guide](../../cdk-rsx-collections/docs/guide.md#graphs) summarizes the layout tradeoffs.

Keep a graph in its owner's private versioned Nyxus `Data`. Parents hold opaque
module attachments and use the owner's service; they do not open its graph field
or memory key. One graph can hold relationships for many vertices. Do not create
a Store module or a separate Minima collection for each vertex.

Minima's compact rooted descriptors own stable payload blocks through the
actor's shared `Root` and provider. Borrow the provider and caller workspace
synchronously. Small adjacencies share graph-owned pages; whole-block rounding,
directory metadata and retained high-water space still matter. See
[Minima ownership](../../cdk-rsx-collections-minima/docs/guide.md#root-drop-and-restoration).

`NyxusGraph` directly owns native retained buffers, including its vertex
directories. It takes no stable provider or workspace and has no Minima
collection identity. Both backends implement the borrowed logical interface
below while keeping their persisted edge/key types and cursor contracts local.

## Minima calls

Import `GraphRead` and `GraphMut` for trait methods. This example uses
`PackedGraph`; the other mutable Minima layouts implement the same traits.
The owner has already admitted at least eight vertices and lends its graph,
provider and workspace inside one actor frame:

```rust
use cdk_rsx_collections_minima::{
    Result, Storage, Workspace,
    graph::{Direction, GraphEdge, GraphMut, GraphRead, NeighborPage, PackedGraph},
};

fn connect_and_page(
    graph: &mut PackedGraph,
    storage: &mut dyn Storage,
    workspace: &mut Workspace<'_>,
    output: &mut [GraphEdge],
) -> Result<NeighborPage> {
    graph.upsert(storage, 0, GraphEdge {
        target: 7, relation: 3, weight: 0,
    }, workspace)?;
    graph.neighbors_into(
        storage, 0, Direction::Outgoing, Some(3), None, output, workspace,
    )
}
```

Construct mutable layouts with `new(storage, vertices, reverse)`. The caller
constructs a reusable `NodeBuffer` and borrows `buffer.workspace()` for each
synchronous scope. `FrozenGraph::build` also takes finite owned entries and an
explicit `FrozenGraphBuildConfig`; it sorts and rejects duplicate identities.
`from_sorted` validates strict ordering. `PackedGraph::from_sorted` additionally
takes caller reverse-permutation scratch; preparation and sorting are build work.

Read `output[..page.written]`. Resume pagination with the last returned edge's
`key()` as the exclusive anchor. An anchor need not exist, and cannot address raw
memory. `has_more` reports another qualifying edge, including when the output
slice is empty. Separate pages are weakly consistent across mutations.

## Direct native calls

Native methods are inherent; Minima's graph traits are not required:

```rust
use cdk_rsx_graph_nyxus::{
    Direction, GraphEdge, NeighborPage, NyxusGraph, Result,
};

fn connect_and_page(
    graph: &mut NyxusGraph,
    output: &mut [GraphEdge],
) -> Result<NeighborPage> {
    graph.upsert(0, GraphEdge { target: 7, relation: 3, weight: 0 })?;
    graph.neighbors_into(0, Direction::Outgoing, Some(3), None, output)
}
```

Construct it with `NyxusGraph::new(vertices, reverse)`. `neighbors` iterates
sorted edges under the graph's borrow; `neighbors_into` provides the same logical
pagination contract as above. `Neighbors` is an exact-size, fused iterator: `len`
and `count` use the exact remaining range length, including across leaves.
Filtered or anchored selection can search index keys and boundary payloads;
an unfiltered, unanchored count needs only adjacency metadata. The service
returns bounded owned results or visits selected values within its frame,
preserving the private owner boundary. The [native crate README](../../cdk-rsx-graph-nyxus/README.md)
owns promotion thresholds, directory growth and mutation tradeoffs.

`apply_batch(&[EdgeChange])` preserves input-order previous values and sequential
semantics for repeated identities. Every actual transition advances revision,
even when later changes in the batch restore the initial value. All input IDs
validate before mutation; grouping, sorting and reverse maintenance remain work.

## Bounded algorithms

### Shared logical reads

[`cdk-rsx-graph`](../README.md) provides `AdjacencyRead`
with associated edge and error types. A shared `&NyxusGraph` implements it
directly. Minima's `graph.adjacency(storage, workspace)` temporarily binds those
borrows; its `GraphRead` implementation remains statically dispatched. A generic
caller can page either backend using the same `neighbors_into` method, exclusive
key anchors and caller-owned output slices. `Neighbor` exposes each record's
identity and weight without changing its persisted representation.

`merge_neighbors` merges sorted pages and emits actual matching records from
both inputs, preserving their weights. Comparison and result budgets stop before
consuming further input; returned progress identifies each unconsumed suffix.
Refill exhausted pages before continuing. The kernel allocates nothing and
claims no durable graph identity. Minima's intersection cursor uses that kernel
after its existing identity/revision admission checks. The
[shared caller test](../../cdk-rsx-collections-minima/tests/graph_contract.rs)
pages both backends and returns exact common neighbors.

### Persisted Minima continuations

| API | Result and budget meaning |
| --- | --- |
| Minima `BfsCursor` | Exact unweighted reachability and shortest hop distance. Constructor limits bound visited/frontier capacity; each resume bounds work, neighbor batches and fresh edge records. |
| Minima `IntersectionCursor` | Streams common `(relation, target)` identities with both weights. Each resume bounds merge work, batches, edges and emitted results. |

Minima cursors own admitted Nyxus continuation data and can be stored by their
owner with the corresponding `CONTRACT` in memory dependencies. They bind graph
identity, revision and vertex count. Either cursor's `resume` returns
`CursorError::Stale` when the graph differs, including after completion. The
caller can report stale as a normal application refusal. `CursorError::Storage`
preserves the underlying failure. Abort a failed persistent update so the IC
can roll back. `Reachability::Unreachable` requires exhausting the search.
Budget or capacity exhaustion returns `Inconclusive`. A valid self path has
distance zero. Weights do not affect BFS distance.

Minima BFS retains its visited table, queue and saved edge batch beyond node
workspace. Include their initialization, capacity and cleanup in complete-call costs.
Algorithm work units are not IC instruction or page-fee guarantees.

Native callers build higher-level algorithms over the IDs exposed by ordinary
adjacency APIs. They own work limits, result bounds, scratch and any continuation
contract. The SDK supplies no native persisted traversal cursor.

No provider, workspace, iterator, graph loan or memory guard crosses `await`.
Save only an admitted continuation or owned request/result, release the frame,
and reacquire the service in the next call.

Services resolve adjacency IDs through their application-owned record mapping
and return bounded owned business results. A diagnostic reduction's count or
checksum cannot stand in for a list of matching records.

## Admission and current scope

Pin each graph's `CONTRACT` and any persisted cursor contracts in its owner's
memory dependencies. `NyxusData` admits retained data; it does not establish
cross-binary layout or interpretation. Generated Store roots compose the actual
physical field closure, compiler class and engine/allocator policies. Consumers
outside that root machinery must supply equivalent proofs themselves.

Graph contracts include exact package source policies. A private representation
or source-policy change can reject KEEP even when field widths remain equal.
An owner's additional application source captures can independently change
admission; see [source-input scope](../../cdk-rsx-store/docs/upgrades.md#contract-admission). Preserve the
complete interpretation dependencies and follow owner-local upgrades. Minima
backend mutation failure and native allocation/internal failure require aborting
the IC execution. The IC supplies rollback; a returned error is not a local
transaction.

Weighted shortest paths, SCC/GRAIL, two-hop reachability labels, automatic record
integrity and native persisted traversals are outside the current APIs. Source
policies and graph tests do not establish universal performance. The native
[graph tests](../../cdk-rsx-graph-nyxus/tests/graph.rs),
[degree-adaptive tests](../../cdk-rsx-graph-nyxus/tests/degree_adaptive.rs),
[Minima graph tests](../../cdk-rsx-collections-minima/tests/graph_pma.rs)
and [cursor tests](../../cdk-rsx-collections-minima/tests/graph_algorithms.rs)
provide SDK-local examples and behavior checks. Verify actual canister lifecycle
and compare populated operation costs separately; see [testing](../../../../docs/sdk-testing.md) and
[measurement](../../../../docs/benchmarks.md).
