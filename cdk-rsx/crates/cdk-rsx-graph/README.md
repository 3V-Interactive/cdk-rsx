# Logical graph reads

`AdjacencyRead` is a statically dispatched synchronous neighbor interface.
It uses each implementation's existing edge/key types and errors. Native Nyxus
graphs implement it for `&NyxusGraph`; Minima graphs lend an `Adjacency` adapter
that owns the temporary storage/workspace borrows.

`merge_neighbors` emits matching records from sorted neighbor slices, retaining
both weights. Caller comparison/result budgets bound its work; its progress
returns the consumed input prefixes. Refill exhausted pages and continue with
unconsumed suffixes. It allocates nothing and stores no cursor or graph identity.
Minima's admitted intersection cursor uses this same merge kernel while keeping
its own durable identity, revision and continuation checks.

Keep adapters and borrowed graph/provider/workspace values within one synchronous
frame. See [the graph guide](docs/guide.md) and
[the cross-backend example](../cdk-rsx-collections-minima/tests/graph_contract.rs).

## Package guides

[Graph guide](docs/guide.md).
