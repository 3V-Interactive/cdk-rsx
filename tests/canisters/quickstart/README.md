# Quickstart

A complete wasm64 canister with one root and an opaque scores module. Public
`put`, `get`, `remove` and `count` endpoints lend a root frame to the bound scores
service. Writes use the native retained map directly.

The scores owner keeps its `MemoryKey` and data private in `scores/memory/v1.rs`.
The root version pins that exact child version through a `ChildSlot`. Transient
services own nonowning bindings; rebuilding them does not pin abandoned modules.
The root attribute owns SDK lifecycle hooks. Its admission catalog checks every
module and allocator carrier before KEEP, and its explicit transient inventory
clears the service graph before the SDK publishes a clean handoff.

Build with `python3 cdk-rsx/ver1/tools/build-app.py --manifest-path
tests/canisters/quickstart/Cargo.toml --out-dir /tmp/quickstart --offline --locked`.
Native tests check mutation and service rebind; actual Wasm lifecycle testing remains a separate gate.
