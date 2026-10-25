# Reactor stored schema checks

This native source fixture includes the actual complete V1 memory file and the
actual public Wire DTO source through relative symlinks. It compiles both
`PhysicalModule` certificates with explicit tagged payloads and private native
Vec/Queue/BTree/Rc allocation graphs. It compares all payload forms against the
public Wire frame: Request with absent/present expiry, Response Reply/Expired,
Notify and Event. The three priority byte tags are fixed golden values.
SavedOption cloning/taking must preserve its immutable retained Rc allocation.

Run with the pinned `ver1/tools/env.sh` and a leased warm target:

```
cargo run --manifest-path research/experiments/2026-10-20-minimal-upgrades/reactor-schema/Cargo.toml --offline --locked
```

These are type/layout and native byte-contract checks. They do not qualify an
IC retained image, allocator lifecycle, transport recovery or Heavy16 behavior.
The complete Rechain behavior/negative tests run separately against the composed
Reactor library. Compact logs and source pins accompany the successful receipt.

At source checkpoint `41fb33cb`, all 20 Rechain behavior tests and three
compile-failure docs pass. The complete Rechain library and dependencies also
pass the pinned wasm64 release check. `checks.json` separates those gates from
the schema fixture and records the compiler and source identities.
