# Typed recursive nodes

`NodeStore<T>` owns a map of bounded node records. A `NodeId<T>` identifies one
node in that store without retaining it. This gives recursive structures a
finite compiled schema:

```rust,ignore
#[derive(Persistent)]
struct Node {
    label: BoundedString<64>,
    children: BoundedVec<NodeId<Node>, 8>,
}

#[derive(Persistent)]
struct Memory {
    nodes: NodeStore<Node>,
    root: Option<NodeId<Node>>,
}
```

`NodeStore<Node>` includes the full node codec in its schema. `NodeId<Node>`
encodes a store namespace and a fresh serial, without recursively including the
node schema. Rust still checks the phantom node type. Each access checks the
store namespace; IDs from another store are rejected. Insertions consume
nonreused serials, including when an enclosing transaction rolls back, so an
escaped aborted ID cannot become a later node.

Use `insert`, `get`, `edit` and `remove` through the ordinary transaction/read
context. Node values have the Map value bound; put large payloads behind Blob or
other resource handles. Those ordinary handles participate in kernel retention.
Logical NodeIds do not: a graph can contain a logical cycle without creating a
resource-retention cycle or requiring a garbage collector.

The store owns every node until explicit removal or store retirement. Removing
a node does not rewrite references to it; later access to its ID returns `None`.
Keeping a NodeId alone does not keep the node or store alive. Applications that
need reachability-based node deletion must implement that policy explicitly.
Creating a fresh store gives a fresh namespace; schema conversion must preserve
or deliberately remap logical identities rather than reinterpret old node bytes.
`UpgradeContext::rebuild_nodes` and `rebuild_nodes_with` preserve the namespace
anchor and node keys while converting values. Use `NodeId::rebind` for links to
the new node type; it changes the phantom type, not the encoded address.
