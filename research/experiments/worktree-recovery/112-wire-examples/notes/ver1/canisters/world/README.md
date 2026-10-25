# World canister

World is a complete cdk-rsx wasm64 canister using retained placement. It owns its
entrypoints, entity operations, versioned memory definitions, Wire API and tests.
Its spatial queries use the R-tree supplied by `cdk-rsx-collections`.
The host opens one Store over retained and stable memory. World keeps its root,
entity map, and R-tree in the default retained storage; shop and workflow show
how independently placed child modules use stable storage through the same API.

- [src/root/mod.rs](src/root/mod.rs) marks the one actor root and generates
  installation/upgrade hooks. [src/lib.rs](src/lib.rs) owns query/update methods.
- [src/world/mod.rs](src/world/mod.rs) implements application operations. The marker
  binds World directly to its opaque child memory after installation/conversion. Typed
  endpoints use `root::read` for queries and `root::with` for updates, with
  shared controller guards on updates.
- [src/api.rs](src/api.rs) converts owned public values and opaque cursor bytes.
  The SDK owns Wire transport and target-specific compilation.
- [src/root/memory/v1.rs](src/root/memory/v1.rs) owns the actor's persisted root.
  Its `world` field pins [src/world/memory/v1.rs](src/world/memory/v1.rs), which contains the
  entity map and R-tree. Each memory directory selects its current version in
  `mod.rs`.
- The build generates `target/ic-apps/world-vN.wire.json` from the typed endpoints. Mutation methods
  require a controller; spatial queries are public. Each query returns at most
  32 entities and reads at most 32 index nodes. Resume with the returned cursor
  and the same rectangle; index mutations invalidate that cursor.
  Client-held cursor bytes are validated as untrusted positions. Modified bytes
  may skip or repeat public results within the requested rectangle, but cannot
  select another resource or bypass the budgets. Cursors grant no permissions;
  applications with restricted queries must authorize the tree and area separately.
- [tests/world.rs](tests/world.rs) checks persistence, spatial results, and
  reclamation. [src/world/tests.rs](src/world/tests.rs) checks public cursor
  validation, including attempted access to an allocation outside the index.

From `ver1`, run `bash tools/run-examples.sh` to build the checked wasm64
artifacts, install all four application canisters and the async qualification
fixture in PocketIC, call their Wire methods, and verify a binary upgrade with
`wasm_memory_persistence = keep`.
The `revision-two` feature changes the binary revision query for that test;
it does not change this application's V1 memory schema.

For native tests, source `tools/env.sh`, then run `cargo test -p world-canister`.
