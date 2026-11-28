# Quickstart

A complete wasm64 canister with one root and an opaque scores module. Public
`put`, `get`, `remove` and `count` endpoints lend a root frame to the bound scores
service. Writes use the native retained map directly.

The scores owner keeps its `MemoryKey` and data private in `scores/memory/v1.rs`.
The root version names that exact child version in `module_memory!`, which
declares its `ChildSlot`. Transient services own nonowning bindings; rebuilding
them does not pin abandoned modules.
The root attribute owns SDK lifecycle hooks. Its admission catalog checks every
module and allocator carrier before KEEP, and its explicit transient inventory
clears the service graph before the SDK publishes a clean handoff.

Set up the pinned compiler, prepare dependencies, and build the fixture using
the [Quickstart build commands](../../../docs/building.md#build-quickstart-from-a-fresh-clone).
Native tests check mutation and service rebind. PocketIC lifecycle checks use
the prepared Wasm.
