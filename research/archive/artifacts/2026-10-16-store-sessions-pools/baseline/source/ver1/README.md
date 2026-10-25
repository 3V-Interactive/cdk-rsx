# cdk-rsx · ver1

A working first implementation of a persistent `Store` for Rust canisters:
shared allocation, typed persistent collections, composed module memory,
automatic rooted lifetimes and typed schema upgrades. One logical kernel combines retained wasm64 memory and stable64 memory, with
typed references between them. The controlled retained-memory profile runs as
real Wasm and is exercised through upgrades in PocketIC.

The application SDK is **cdk-rsx**, our wasm64-only fork of the IC Rust CDK,
with this Store as its only persistence system. It includes typed Candid
entrypoints, async calls, executor, timers and management helpers. Takt, Reactor
and Rechain are not ported yet; the example apps reproduce their storage patterns.
See the [SDK guide](crates/cdk-rsx/README.md) and [fork provenance](crates/cdk-rsx/UPSTREAM.md).

All library and tool crates use the `cdk-rsx` prefix:

| Crate | Role |
| --- | --- |
| `cdk-rsx` | Canister SDK, typed endpoints and root lifecycle |
| `cdk-rsx-store` | Store, persistent collections and typed upgrades |
| `cdk-rsx-store-derive` | Persistent codecs and upgrade-plan derives |
| `cdk-rsx-platform` | Retained/stable adapters and runtime allocator |
| `cdk-rsx-wasm` | Final Wasm validation and startup transformation |
| `cdk-rsx-candid` | Interface generation from typed endpoints |
| `cdk-rsx-bench` | Native storage benchmarks |

Applications import storage types as `cdk_rsx_store`; the SDK also reexports
that API as `cdk_rsx::store`. Examples depend directly on the Store crate so
their derives resolve its compile-time contracts.

## Start here

Read the [application memory conventions](../convention.md) for folder layout,
root setup and composed V1 → V2 upgrades.

```sh
cd ../icrustmem/ver1
bash tools/wasm-retain/setup.sh
./tools/check.sh
./tools/run-examples.sh
```

These scripts place dependency caches, build artifacts and temporary files inside
`ver1/`. Cargo defaults to wasm64. Native checks select the host target using the same
pinned workspace compiler as Wasm builds. The Wasm integration uses
`wasm64-unknown-unknown` and Python 3; its build script installs a pinned nightly
and standard-library sources into `.rustup/` inside this version. The IC smoke
script uses a pinned PocketIC server and may download it into `tmp/`.

Each example is a self-contained Cargo crate under `canisters/`, owning its IC
entrypoints, domain code, memory versions and tests. Start with the
[quickstart entrypoints](canisters/quickstart/src/lib.rs) or the
[shop entrypoints](canisters/shop/src/lib.rs). `./tools/run-examples.sh` builds
controlled wasm64 binaries, installs all four apps plus an async qualification fixture in PocketIC, calls their Candid
methods, upgrades each to a changed binary with retained memory, and checks the
saved application state. The [example guide](docs/examples.md) links each service
and explains the lifecycle.

The actor declares its selected root once with `#[cdk_rsx::root]`.
The macro generates initialization, a pre-upgrade drain guard, post-upgrade and allocator integration.
Root V1 declares `actor_memory!(Memory)`; a successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Fresh installation constructs
the selected current root directly. An upgrade checks the saved predecessor
contract and runs the typed conversion to completion inside the generated
`canister_post_upgrade`. Shop has no public migration-maintenance phase.

```rust,ignore
// root/mod.rs
#[cdk_rsx::root(bindings = crate::scores::Scores,
    bind = |_, saved| Ok(crate::scores::Scores::bind(saved.players)))]
pub mod memory;
// Business methods live in scores.rs; root only attaches and binds its memory.
```

A later Candid update accesses the saved root through a synchronous closure:

```rust,ignore
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn put(player: u64, score: u32) {
    root::with(|app| app.put(player, score));
}
```

The [quickstart](canisters/quickstart/src/lib.rs) implements this pattern.
`root::with` lends a view of startup-bound services, runs the operation and releases Store access before
returning. Async methods return owned values from that closure before awaiting
an IC call, then acquire the root again after the reply. The CDK also rejects
scheduling a call while its advanced Store lease remains held.

The applications attach one actor memory root containing nested modules. Shop V2
converts inventory entries and stock Cells, adds stable pricing and adopts
unchanged settings/descriptions. Conversion and cleanup complete during the
upgrade. See [memory conventions](docs/memory-conventions.md).

`VecMemory` remains the native unit-test backing. The IC host opens one
`Store<HybridMemory<RetainedMemory, StableMemory>>`. Shop keeps inventory in
retained memory and settings in stable memory; workflow places its child module
in stable memory. Quickstart and world use the retained default. All have one
root and one namespace. The [whitepaper](design/kernel.md) describes this memory
architecture, dynamic nested conversion and remaining qualification limits.

Ordinary records use plain `#[derive(Persistent)]`. Each complete memory boundary
uses `#[derive(Persistent, MemoryContract)]` in its `memory/vN.rs`; compilation
obtains the revision from `vN` and validates the complete contract. The actor
root additionally declares `cdk_rsx_store::actor_memory!(Memory);` for installation
behavior. The codec describes field names and nested types,
independently of that revision or the Rust type's name and path. See
[schema authoring](docs/schema.md).

Creating a module establishes its protected owner-root anchor before running
the initializer. Subsequent resources under that owner participate in automatic
graph lifetime accounting. Persisting a handle pins its target. Removing its
last persisted reference, or leaving a new resource unattached at commit, makes
it eligible for retirement. Moving a handle between containers in one command
preserves it; a Rust copy of a handle alone is not a durable pin. Shared children
survive until the last pin disappears. Commit examines only touched candidates.
`Module::update` performs up to eight reclamation work units before the user
operation; installation drains its root's retirement queue before returning.
Physical cleanup follows counted edges in bounded steps, without decoding
application values or tracing the Rust heap. Idle canisters may retain queued
physical garbage until another update or optional reclaim operation; it is not
an additional application root. Raw unrooted owners retain explicit lifetime
APIs. Actor mode rejects other owners and independent named roots.

`Codec::CONTRACT` is a 32-byte, domain-separated SHA-256 identity computed
during compilation. Derives and typed collection handles recursively incorporate
names, bounds, reference depth and child contracts; `ModuleRef` includes its
child revision. The 104-byte root catalog stores this identity beside compact
`SCHEMA` and explicit revision. Binding compares compiled constants with saved
bytes; no runtime schema hashing or object-graph scan occurs. This is a strong
digest, not mathematical collision freedom or proof of handwritten codec
correctness. Custom codecs, raw resource IDs and fixed library layouts remain
trusted declarations. Custom composites must propagate their child contracts.
Per-object framing and migration alias checks still use compact `u64 SCHEMA`.

The retained profile is wasm64 with a 6 GiB total address limit. Choose a child
module's storage with `ModuleRef::new_in(tx, Storage::Stable, constructor)`;
its saved handle works from either arena. Updates inherit that child's persisted
placement for new allocations. Both arenas share write scopes and reclamation.
The hybrid kernel requires keep-memory upgrades because shared metadata remains
retained, even when application payloads are stable. See [storage placement](docs/backends.md).

## What is implemented

| Layer | Implementation |
| --- | --- |
| Shared allocation | Retained/stable routing in one namespace, buddy arenas, small automatic placement groups, free-space reuse, kernel-qualified resource identities and allocation incarnations |
| Resource lifetimes | Compiled typed reference depths, exact unranked cycle fallback, automatic rooted lifetimes, counted pins and bounded reclamation |
| Mutation failure | Immediate IC trap; the host rolls back the whole execution across both memories and all earlier write scopes |
| Schemas | Structural codecs, build-time field/variant identity and collision checks, bounded encodings and reference visitors; one revision per memory boundary |
| Module roots | One marked actor root; raw stores may use named roots; compile-time contract/revision checks, typed child ModuleRef handles and stale-generation checks |
| Migration | Generated actor install driver, typed nested Map/ModuleRef/Cell conversion, tracked creation and aliases; advanced resumable engine |
| Wasm memory | Separate transient/durable zones, reusable transient allocator, controlled static initialization, retained-anchor validation |
| Extensibility | Collections own their layouts and algorithms over the same checked `StoreRead`/`StoreWrite` interface |

`Store::write` lends a scoped mutation capability; it has no undo buffer,
transaction journal, savepoints or separate commit protocol. A persistent
mutation failure immediately traps the IC execution, rolling back **all** its
writes, including earlier successful scopes. Lifecycle conversions use the same
host boundary for the whole installation. Pure preflight reads and detached edit
callbacks can return errors before changing memory. Validate expected business
rejections before mutation. An ordinary error reply outside a mutation boundary
does not roll back an IC execution.

Native recovery tests simulate that host boundary with snapshots in test support;
production Store code neither snapshots nor catches panics. Do not catch a native
storage panic and continue using the partially modified Store without restoring
its complete backing. On the IC the trap is uncatchable by Rust code.

## Data structures

| Structure | Layout / behavior | Details |
| --- | --- | --- |
| `Map<K,V>` / `Set<K>` | Compact small maps, then B+ trees; separate key indexes and packed value slabs; key-only cursors | [Map](docs/map.md) |
| `Cell<T>` | Independently mutable bounded record, reference-aware replacement and edit | [Cell](docs/cell.md) |
| `Deque<T>` / `Queue<T>` | Chunked endpoints; small values inline; bounded prefix pruning | [Sequences](docs/sequences.md) |
| `HistoryRing<T>` | Indexed retained window and absolute sequence identities | [Sequences](docs/sequences.md) |
| `AppendLog<T>` | Absolute append positions, indexed pages and bounded prefix pruning | [Logs](docs/log.md) |
| `NodeStore<T>` / `NodeId<T>` | Typed recursive logical nodes with explicit store ownership | [Nodes](docs/nodes.md) |
| `Blob` / `BlobBuilder` | Immutable chunked bytes, incremental construction, radix-indexed reads | [Blobs](docs/blobs.md) |
| `RTree` | Independent spatial nodes, splits, bounded CondenseTree deletion and intersection cursors | [Spatial](docs/spatial.md) |

Collections store typed durable handles, so a map can contain cells, other maps,
queues or blobs. They share allocation; no virtual-memory slot is assigned per
collection. The R-tree demonstrates that this interface supports a different node
layout and algorithm rather than forcing every structure through Map.

Collection modules compiled into the canister can allocate index, payload or general groups and read selected byte
ranges. Map uses this interface to keep searches away from values: misses,
membership checks and key scans request no payload bytes; a successful `get`
requests the selected encoded value. Groups begin with small extents rather than
reserving 8 MiB per collection. See the [identity and locality design](design/automatic-locality.md).

## Applications and upgrades

Run `./tools/run-examples.sh` to install and exercise these services in PocketIC,
or open the [example guide](docs/examples.md):

- **quickstart:** Candid `put` / `get` over a map attached during installation.
- **shop:** real V1-to-V2 schema deployment, nested inventory/settings/pricing,
  stock conversion, immutable descriptions and bounded upgrade/reclamation.
- **workflow:** nested execution/node state, generated phase variants, ready
  queues, bounded history and immutable input.
- **world:** entity records and a spatial index updated together.

Run `cargo test --workspace` for reopening, failed-operation rollback, upgrade
resumability and cleanup checks. Use `cargo test -p shop-canister` to focus on
the shop, or select another canister package. Those fixtures live in test files; canister entrypoints expose domain operations
and bounded maintenance. The PocketIC application harness lives in `tests/apps/`.

Bound services keep their writable memory identities private. A port to Rechain would
invoke these owner operations through its existing authorized commit boundary;
this repository does not implement a replacement dispatcher.

## Real IC/Wasm checks

```sh
./tools/wasm-retain/smoke.sh
```

The [Wasm tool](tools/wasm-retain/README.md) builds independent binaries, transforms
and checks their memory layout, then installs/upgrades them in PocketIC. It tests
persistent kernel/collection state, fresh statics, transient allocation reuse,
trap rollback and fail-closed upgrade cases. The profile has explicit fixed memory
zones; it is a tested integration profile, not automatic compatibility with every
Rust runtime or linker configuration. See [IC tests](tests/ic/README.md).

The transform controls memory initialization and allocation integration. The
separate cdk-rsx runtime supplies calls, callbacks and timers. Its generated
pre-upgrade guard requires drained callbacks and tasks before transient state
can be rebuilt; ordinary futures do not survive upgrades.

The [validation and review record](docs/verification.md) lists the executed checks,
review findings and commands to reproduce them.

## Measurements

[Benchmark instructions and results](docs/benchmarks.md) distinguish native timing
and backing-memory byte counts from IC instruction-counter samples. Native
`std::collections::BTreeMap` is a nonpersistent reference; its times are not a fair
standalone claim about persistence overhead versus another persistent system.

The current [scaling suite](benchmarks/results/scaling/README.md) covers 70,000
resources, backlog-independent opening, large typed attachments and dynamic
aliased child upgrades. The [routing suite](benchmarks/results/hybrid/README.md)
meters retained/stable access separately. Earlier map/locality matrices remain
historical snapshots. Reports record source and executable fingerprints; the
[verification record](docs/verification.md) identifies the actual IC scale probes.

## Design and limits

- [Storage format and allocator](docs/storage-format.md)
- [Versioned memory conventions](docs/memory-conventions.md)
- [Schema authoring](docs/schema.md)
- [Structural schemas and memory revisions](research/structural-schemas.md)
- [Module and migration API](docs/modules.md)
- [Implemented scope and qualification limits](docs/status.md)
- [Design whitepaper snapshot](design/kernel.md)
- [Port requirements snapshot](design/needed.md)
- [Research and earlier peer review](design/research/README.md)
- [Hybrid-memory findings](research/hybrid-memory.md)
- [Wasm64 implementation findings](research/wasm64.md)
- [Canister lifecycle and Candid host findings](research/canister-lifecycle.md)
- [Automatic identity and upgrade findings](research/automatic-identity-upgrades.md)
- [Motoko memory-convention findings](research/versioned-memory-conventions.md)
- [Upgrade authoring and replay contract](research/upgrade-authoring.md)
- [Map locality findings](research/map-locality.md)

The design snapshots describe the wider architecture. `docs/status.md` identifies
what this implementation actually supplies. Published layout compatibility must
be established deliberately before deploying valuable application state; this
repository currently defines a development V1 with no historical compatibility
adapters.
