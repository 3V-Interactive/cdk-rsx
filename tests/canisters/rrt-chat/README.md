# Chat canister

The chat reducer owns users, channels, message histories and replay windows in
`chat/memory/v1.rs`. Other services use its read-only selectors and dispatch typed
actions through the shared Rechain runtime. Workflow state and its generated
definition live under `workflows/send/`; submitted payloads are immutable retained
values, with the original logical admission bounds.

The root attaches module owners and binds one shared Reactor scheduler, Rechain
runtime and Takt runtime. Endpoints borrow one root frame; no view crosses an
await. Native tests cover authorization, duplicate/conflicting nonces, bounded
retention, population atomicity, delivery counters and workflow query authority.

```sh
source tools/env.sh
cargo test --manifest-path tests/Cargo.toml --locked --offline -p rrt-chat-canister --lib
```

The SDK owns allocator and lifecycle entry points. The closed catalog lists the
root, reducer, workflow and library module contracts before retained pointers are
opened. KEEP requires business and transport work to drain; native tests do not
substitute for actual Wasm lifecycle qualification.

Fresh canonical wasm64, public population/membership/workflow calls and drained
same-artifact KEEP pass. The [smoke packet](../../../research/experiments/rrt/qualification/native-promotion-2026-10-20/examples/README.md)
records exact sources and bytes; it makes no full-load throughput claim.
