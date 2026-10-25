# cdk-rsx-collections

Standard persistent structures over the public `cdk-rsx-store` interface:
`Map`, `Set`, `Cell`, `Deque`, `HistoryRing`, `AppendLog`, `Blob`, `NodeStore`
and `RTree`. This crate owns their algorithms, layouts, scoped views and
collection-specific upgrade adapters. Store owns allocation, typed objects,
reference lifetimes, two memory arenas and generic root/module conversion.

```rust,ignore
use cdk_rsx_collections::{Map, UpgradeCollections};
use cdk_rsx_store::{MemoryContract, Persistent, Result};
```

Save a handle in a module's versioned memory record. Generated field access lends
its scoped view, so ordinary service methods need no Store argument:

```rust,ignore
self.memory.entries()?.put(key, value)
```

Views expose fallible Rust iterators, ordered navigation and mutation helpers:

```rust,ignore
let entries = self.memory.entries()?;
let page = entries.iter_rev()?.take(20).collect::<Result<Vec<_>>>()?;
entries.edit(&key, |value| { value.enabled = true; Ok(()) })?;
```

Iterator items are owned values wrapped in `Result`. Each step releases its
Store borrow; mutation invalidates continued traversal of that collection.
`read_page` names allocated pages separately from lazy `range`/`iter`. Bounded
clear/retain passes preserve identity and reference accounting. Copying a handle
aliases the same resource; `copied` builds an independent tree.

Import `UpgradeCollections` for `cx.rebuild_map`, `rebuild_map_with`,
`rebuild_nodes`, `rebuild_nodes_with` and `convert_cell`. The Store's generic
engine supplies bounded progress, shared aliases, activation and cleanup.

Collection implementations use the same public `CollectionAccess`, `MemoryField`
and `CollectionConversion` APIs available to independent crates. These are trusted
compiled implementation interfaces; there is no runtime plugin registry or
privileged built-in collection path. Cell delegates to Store's shared object
engine rather than duplicating record storage.

See [application conventions](../../../convention.md),
[scoped collection guide](../../docs/collections.md),
[structure documentation](../../README.md#data-structures), and the
[Store-only collection example](../../examples/custom-collections/README.md).
