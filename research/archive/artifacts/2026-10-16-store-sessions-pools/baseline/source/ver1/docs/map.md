# Ordered maps and sets

Rooted resources use automatic lifetime accounting: deleting the final saved
handle queues reclamation at commit. Shared aliases survive; Rust-local handle
copies are not pins. The explicit lifetime APIs below also serve raw unrooted
kernel owners.


`Map<K, V>` is a small typed durable handle. Each map has its own root and shares
kernel allocation with other collections. A map instance does not reserve an IC
MemoryManager slot. The collection stores bounded encoded keys and values;
large payloads should live in separate blob resources and enter the map as handles.
Use bounded codecs such as `BoundedString<128>` for persistent text; unbounded
`String` is intentionally not a persistent map value codec.

Applications create collections once, save their handles in their module memory,
and reopen access through the owner context on each execution. Ordinary map use
looks like this:

```rust
use cdk_rsx_store::{Store, Persistent, MemoryContract, VecMemory};
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::module::Module;

mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Scores {
        pub(super) players: Map<u64, u64>,
    }
}
use v1::Scores;

let mut store = Store::format(VecMemory::new())?;
let scores = Module::create(&mut store, |commit| {
    Ok(Scores { players: Map::new(commit)? })
})?;
scores.update(&mut store, |commit, root| root.players.put(commit, 42, 100))?;
assert_eq!(scores.read(&store, |read, root| root.players.get(read, &42))?, Some(100));
# Ok::<(), cdk_rsx_store::Error>(())
```

The boundary derives its revision from `v1`, following the application
[`memory/vN.rs` convention](memory-conventions.md).

`VecMemory` is the host test backend in this example. The collection talks to the
storage context, so its algorithms do not depend on that backend. An application's
module root persists `players`; `Module::<Scores>::open(&store)` rebinds it after
an upgrade. No numeric owner or memory slot is selected by application code.

## Value semantics

| Operation | Result | Purpose |
| --- | --- | --- |
| `get(read, &key)` | `Option<V>` | Decode one owned value snapshot |
| `contains_key(read, &key)` | `bool` | Test membership without reading value payloads |
| `put(commit, key, value)` | `()` | Insert or replace, discarding the old value |
| `swap(commit, key, value)` | `Option<V>` | Insert or replace and return the old value |
| `remove(commit, &key)` | `bool` | Delete without decoding the discarded application value |
| `take(commit, &key)` | `Option<V>` | Delete and return the old value |
| `len(read)` | `u64` | Read the saved item count |
| `first(read)`, `last(read)` | `Option<(K, V)>` | Read an ordered endpoint |

Every operation also returns `cdk_rsx_store::Result`. A decoded record is a snapshot;
changing it does not persist anything until an explicit write applies it. Collection
handle values preserve identity when copied, so editing a child map through one
alias is visible through every alias to that same child map.

For a module root containing `accounts: Map<u64, Map<u64, u64>>`, nested updates
use the same callback context:

```rust
accounts_module.update(&mut store, |commit, root| {
    let balances = Map::<u64, u64>::new(commit)?;
    root.accounts.put(commit, 42, balances)?;
    balances.put(commit, 1, 100)?;

    let same_balances = root.accounts.get(commit, &42)?.unwrap();
    same_balances.put(commit, 1, 125)?;
    assert_eq!(balances.get(commit, &1)?, Some(125));
    Ok(())
})?;
```

A nested handle is an alias, not an instruction to recursively delete its target.
Rooted owners automatically retire a child after its last persisted reference
is removed. Shared aliases keep it alive. Raw unrooted owners retain explicit
retirement/disposal APIs. Replacing a Rust-local handle does not alter saved
references; mutations must go through the persistent container API.

## Ordered traversal

`range` accepts `std::ops::Bound<&K>` endpoints and a maximum result count:

```rust
use std::ops::Bound::{Included, Excluded};

let page = scores.read(&store, |read, root| {
    root.players.range(read, Included(&100), Excluded(&200), 25)
})?;
```

The limit bounds returned items. Values are also individually size-bounded. It is
still the caller's responsibility to choose a useful application work budget;
asking for every item materializes a potentially large host vector.

A cursor returns one entry at a time and captures the map mutation revision. If
another operation changes that map, continuing the cursor returns
`Error::StaleCursor`. It is neither an immutable snapshot nor a durable migration
checkpoint. For work spread across messages, persist the last completed logical
key and reopen strictly after it, with an explicit policy for concurrent writes.

For key-only work, `keys` uses the same bounds and result limit as `range`, and
`MapCursor::next_key` advances without fetching a value:

```rust
let keys = scores.read(&store, |read, root| {
    root.players.keys(read, Included(&100), Excluded(&200), 25)
})?;
```

These operations read the map's index nodes and kernel metadata. They do not
request the leaf payload slab. Use them for membership indexes and scans that
need identifiers but not the associated records.

`Set<K>` wraps the same ordered storage for membership. Its interface includes
`insert`, `remove`, `contains`, `len`, and bounded `range`.

## Storage and limits

The collection module owns ordering, node representation, promotion and splits.
The kernel supplies automatic resource identities, owner validation, block
allocation, placement classes and transactional access. This boundary is also
available to other structures;
ordered-map nodes are not a universal storage format forced onto queues or spatial
indexes.

The map separates navigation from values. Branch nodes contain separator keys
and child addresses. Leaf index nodes contain ordered keys and offsets and lengths
into a separate packed payload slab. Values from one leaf share a slab; a scalar
value does not need its own kernel block and block header.

```text
Map root -> branch: separator keys + child addresses
                  -> leaf index: keys + payload offsets/lengths
                                 |
                                 +-> packed leaf payload slab
```

Never-promoted compact maps use shared-pool blocks for their separate index and payload slab,
without reserving allocation groups. On promotion beyond the compact capacity,
the map automatically creates `AllocationGroup`s with `AllocationRole::Index`
and `AllocationRole::Payload`, copies both compact blocks into those groups and
frees the shared blocks in the same command. A new empty map allocates neither group,
and a set with no reference-bearing keys needs no payload group. A promoted map
with zero-byte values creates a payload group only when payload bytes first appear.
The allocator manages placement; application code never assigns map slot numbers. This keeps the plug-in boundary useful for other structures:
an R-tree can choose its own node representation and a blob can allocate payload
chunks without adopting the map layout.

The map uses a compact representation for small collections and an independent
B+ tree for larger ones. Compact capacity is the smaller of eight entries and the
calculated leaf capacity. A nonempty tree keeps its larger node capacity after
promotion. A completely emptied map starts with a compact node on reinsertion,
while retaining any existing allocation groups for reuse. Never-promoted small maps therefore
avoid per-map locality reservations; their shared blocks may occupy pages alongside
other compact maps. Their key-only operations still request no value payloads.
Index capacities depend on the key codec's declared maximum size, with at most
32 entries per node. Larger values do not reduce the number of keys that fit in
the leaf index. Payload slabs grow from the actual encoded contents, reserving
the usable capacity of the selected allocator size class, rather than immediately
reserving every value's maximum size. The kernel's `allocation_capacity` helper
accounts for allocation headers, avoiding a second rounding into a larger class. Encoded keys are limited to 512 bytes and values to
4096 bytes. These are version-one layout limits, not limits on the size of a
separate blob referenced by an entry. Codec framing contributes to encoded size.
A published key codec and its ordering are part of the persistent contract;
changing them requires rebuilding the index through a module migration.

Lookup scans bounded separators and leaf slot headers, decoding comparison keys.
A missing-key lookup and `contains_key` stop at the index. A successful `get`
requests only the selected value's byte range from its payload slab, then decodes
that value. Key-only traversal follows leaf links without fetching slabs. These
are guarantees about requested storage byte ranges, not guarantees about physical
IC page faults, operating-system reads or CPU cache lines. A physical page brought
in for one successful value read can also contain other values from that slab.

Mutation loads bounded leaf contents and rewrites the affected leaf's packed slab,
including adjustments for splits or merges. It updates the affected tree path and
does not rewrite the whole map. Grouping values avoids a separate allocation for
every small scalar, at the cost of rewriting neighboring values on a leaf mutation.
The declared `V::MAX_SIZE` bounds this work; larger maxima can produce larger leaf
slabs. Put large or independently updated records behind `Blob` or `Cell` handles
when that tradeoff fits the application. Membership and discard operations do not
decode discarded application values; removal still reads the bounded leaf data it
must repack.

Each leaf entry carries a reference ledger for its key and value beside the value
in the payload slab. The map adjusts kernel retention counts from this ledger
without decoding a discarded value. Searches and `get` do not read the ledgers;
leaf mutation reads them when adjusting retention or repacking the slab.
Internal separator keys duplicate encoded bytes for navigation, and do not add
another retaining occurrence.

This implementation is a baseline to measure. The limits and selected B+ layout
are not a claim that it outperforms every alternative. Benchmark it with the
application's key distribution, value sizes, number of map instances and mutation
patterns. Native benchmark results do not establish IC instruction or cycle
costs. Measure nested control-record changes separately from large payload
writes.

## Verification

`crates/cdk-rsx-store/tests/map.rs` compares public behavior with independent
`std::collections::BTreeMap` and `BTreeSet` models. It covers deterministic mixed
updates, variable-size entries, repeated reopen, inclusive and exclusive ranges,
ordered cursor traversal, cursor invalidation, nested aliases, many independent
maps, full-size codec profiles, reference multiplicity and rollback of a batch
that grows a tree. Storage-read tests additionally check that membership, missing
keys and key-only cursors do not read value payloads, and that a successful lookup
reads only its selected value range. Logical tests do not depend on a specific
physical fanout or node count. The focused command is
`cargo test -p cdk-rsx-store --test map --test map_locality`, using the workspace-local environment
described in [BUILDING.md](../BUILDING.md).
