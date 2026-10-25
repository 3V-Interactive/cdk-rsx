# Nyxus ordered Map

`cdk_rsx_collections::nyxus::Map<K,V>` is a transparent Nyxus-allocator BTreeMap.
It exposes ordinary Rust get/insert/remove/entry/range/iteration operations under
the owning module's data guard. K and V must satisfy `NyxusData`; ordering uses
K::Ord. It is currently a B-tree, not the removed encoded Store's B+tree.

Searching and mutation use direct native access, without per-entry encoding or
Store retain/release. Keys/values and private tree nodes enter the physical ABI
catalog. An unchanged map can move into a successor module without copying rows.
A changed value layout or ordering requires explicit reviewed conversion.

Guards cannot escape a scope or cross await. Release mutable guards before
callbacks or reentrant service calls. Returned borrowed references have ordinary
Rust lifetimes. For client pagination, carry owned keys and bound request work.
There is no persistent snapshot implied by a range iterator.

See [collections](collections.md) and [conventions](../../convention.md). Historical
encoded cursor, bulk-writer and private-node APIs are not current interfaces.
