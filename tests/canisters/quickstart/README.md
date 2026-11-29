# Quickstart

A complete wasm64 canister with one root and an opaque scores module. Public
`put`, `get`, `remove` and `count` endpoints lend a root frame to the bound scores
service. Writes use the native retained map directly.

The scores owner keeps its `MemoryKey` and data private in
[`scores/memory/v1.rs`](src/scores/memory/v1.rs). The [root version](src/root/memory/v1.rs)
names that exact child version in `module_memory!`, which declares its
`ChildSlot`. Transient services own nonowning bindings; rebuilding them does
not pin abandoned modules.
The root attribute owns SDK lifecycle hooks. Its admission catalog checks every
module and allocator carrier before KEEP, and its explicit transient inventory
clears the service graph before the SDK publishes a clean handoff.

Use the [release Quickstart build](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#build-quickstart)
with the tools bundle, or the [checkout build](../../../docs/building.md#build-quickstart-from-a-fresh-clone)
with a harness clone. Native tests check mutation and service rebind.
PocketIC lifecycle checks use the prepared Wasm.

## Pass the initial score from a generated client

The [root](src/root/mod.rs) declares `arguments = (u64, u32)` and forwards
the tuple to the scores owner for installation. The generated descriptor
places the complete Rust tuple in one outer Wire slot. Build the constructor
codec from `descriptor.constructor` and `descriptor.types` using the
application's `.wire.runtime.mjs`, then pass `initCodec.encode([[1n, 23]])`
as the raw install argument for player 1 and score 23.

Import `get` from the generated `.wire.ts` to read the initial score. Send
`get.encodeRequest([1n])` to `get.methodName`, then pass the raw reply to
`get.decodeResponse`. The result is `{ some: 23 }`. The installed runner
checks this row at install, after populating the map, and after KEEP.
[Generated-client runner](../../pocketic/packaged-quickstart.mjs)
