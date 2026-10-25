# Scoped stable Takt state

`v1.rs` owns the complete saved execution/node/task graph, exact requests, history,
shared runtime accounting, metrics and tracing defaults. It imports fixed
container/principal contracts rather than live engine or public DTO definitions.
There is one typed module per engine and one shared Runtime module.

`Workflow<D,E>::create(scope)` and `RuntimeMemory::create(scope)` produce detached
owners for root attachment. Engine and Runtime bind module references once;
`view(access)` borrows the existing actor frame. Mutation requires the actual
write Scope. Node tables use ordered stable maps with monotonic IDs; removing a
node preserves traversal order. Nodes have no individual Store resource.

Saved maps, sets, queues, vectors and scalar records use the stable arena.
Immutable data/error values use reference-counted Wire blobs; exact request
and child bytes use stable scalar slices. Fixed codecs own the saved format.
The private Cell wraps a unique stable record with checked alias loans and a
Store loan. Guards write back their decoded record before releasing those loans.
Forgotten guards fail frame finalization, and queries cannot write.

Decoded snapshots do not own another durable edge. New saved edges explicitly
share their immutable owner, and concrete node/task/execution replacement logic
retires changed fields. Temporary local tasks created and consumed before row
writeback also retire their unpublished owners. Removing nodes or forgetting an
execution recursively retires the actual saved graph.

Application-owned `PayloadContract` implementations bind data/error declarations
and interpretation dependencies. Stable contracts certify each encoded record
and its ownership rules; physical catalogs certify the fixed kernel anchors.
Module IDs alone cannot discover a child's data type,
so root admission lists every reachable module contract explicitly. Equal layout
does not authorize a changed key comparator, Drop interpretation or data meaning.

Definitions, mappers, custom size functions and runtime hooks run outside broad
saved-row mutable guards. Direct completion commits acquire fallible loans before
row edits and stage displaced application values until all guards end, including
failure paths. Other interpreter paths keep detached callback snapshots where
selector visibility or reentry requires them. No borrowed view crosses await.
Owned native/handler cleanup opens a fresh Store frame after a real callback trap.

Requests preserve original bytes and addresses through retries and uncertainty.
Logical completion does not release a physical callback permit. KEEP requires
full business/transport/callback drain and explicit transient service teardown.
Native behavior and allocation-accounting tests, complete application IC tests
and SDK lifecycle gates establish different parts of that contract. The current
root still preserves tiny native Store/module anchors. Historical experiment
receipts remain under research; a fresh binary is qualified separately.

The standalone `tests/state-contract` fixture checks the real compiled state
closure and rejects query writes and escaped guards. It is not a second memory
implementation or a compatibility path.
