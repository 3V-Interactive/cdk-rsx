# Reactor, Rechain and Takt on cdk-rsx

RRT uses the native retained-memory SDK. One actor root owns typed modules;
ordinary Rust collection algorithms operate directly on retained allocations.
There is no per-row Store ownership graph, encoded-retained backend or previous
kernel compatibility mode.

| Crate | Responsibility |
| --- | --- |
| `cdk-rsx-common` | Shared errors and pure logical payload bounds. |
| `cdk-rsx-reactor` | Durable ordered delivery, response mailboxes, shared scheduling, callback permits and timers. |
| `cdk-rsx-rechain` | Synchronous typed reducer validation/commit, local canonical history, replay identities and certification. |
| `cdk-rsx-takt` | Typed workflow graphs, immutable saved requests, uncertainty, event coordination and logical/physical call accounting. |
| `cdk-rsx-takt-generator` | Format-1 JSON validation and typed Rust definitions with source maps. |
| `cdk-rsx-dcid` | DCID encoding and the shared identity vectors used by chat. |

The SDK lives under `ver1/crates`: `cdk-rsx-memory` owns the retained allocator
and `RetainedData`; `cdk-rsx-collections` owns native collections and shared
immutable payloads; `cdk-rsx-store` owns opaque module lifetimes and scoped
access; `cdk-rsx-memory-abi` certifies the supported compiled representations.
Store depends on Memory and does not know concrete Collections handles.
The SDK owns the canister's transient global allocator.

Applications keep complete initial types in owner-private `memory/v1.rs`, select
them through `memory/mod.rs`, and compose children through the actor root.
`RetainedData` rejects ordinary global-allocator containers, code pointers,
references and trait objects. A physical certificate is a separate, narrower
requirement: unsupported enum/container layouts fail compilation. Explicitly
tagged saved enums use the checked `Tagged` derive. Semantic memory contracts
also bind interpretation such as key ordering; equal layout alone never
permits a changed comparator.

Services bind nonowning module references once. Queries borrow read scopes;
updates share one write scope. No view, data guard or transient collection borrow
may cross an await. Reducers validate only their action, immutable configuration
and their own memory. Rechain alone invokes commit callbacks. Other services
read reducer state through selectors and submit typed actions.

Each canister uses one shared Reactor scheduler and one shared Takt runtime.
Transport retries preserve exact bytes, sequence, origin and response address.
Timeouts do not cancel physical calls or authorize replacement effects.
An uncertain request remains blocked until its original outcome is reconciled.
Bounded Wire owns internal messages and public application interfaces; fixed IC
management protocols retain their required external encoding.

Root modules use the SDK lifecycle attribute:

```rust
#[cdk_rsx::root(
    init = initialize,
    restore = restore,
    check = check_upgrade,
    shutdown = shutdown,
    arguments = Args,
)]
pub mod memory;
```

KEEP requires all business work, addressed transport, callbacks and executor
futures to drain. Registered transient roots are dropped before the clean
marker is published. The transformed Wasm checks raw bootstrap facts, replays
new statics, and admits the complete compiled source/physical catalog before
opening retained allocator or module pointers. Typed version conversions consume
the declared source owners and attach the target owners synchronously. An IC
trap rolls back executable and memory changes; Store adds no undo journal.

`rrt/bench/fourcans` contains the seven generated matched-workload graphs.
`rrt/examples/chat` and `rrt/examples/rechain-basic` are the current application
ports. `rrt/tests/arena-probe` exercises nested V1/V2 roots and opaque children;
`rrt/tests/callback-probe` exercises real awaited callback traps and timer
cancellation; `rrt/tests/fourcans-wire-verify` independently verifies blocks.
Rechain archives and asynchronous Readers are not implemented in this SDK
version. Their former examples, runners and unused library APIs have been
removed. Public chain descriptors truthfully report local storage and no remote
archive fleet.

Build with the pinned compiler and checksum/content freshness:

```sh
source ver1/tools/env.sh
cargo metadata --manifest-path rrt/Cargo.toml --locked --offline --format-version 1
cargo test --manifest-path rrt/Cargo.toml --locked --offline --workspace
```

`ver1/tools/build-app.py` and `rrt/tools` produce checked wasm64 artifacts and
fresh generated Wire metadata. The production transformer has one closed-catalog
startup path. Historical experiment artifacts remain evidence, not alternate
production build targets. The [repository convention](../convention.md) defines
current memory ownership and authoring rules.

The selected implementation before path/package promotion measured **115.089B
instructions / 49 rounds**, against the latest matched Motoko **118.381B / 49**.
Those are pre-promotion measurements, including memory tracking charges, not
pure CPU counters. Earlier 386.486B results describe the replaced kernel.
The promoted crates first passed 140 focused native checks; the full workspace
with the chat/basic ports and restored generator coverage passes 176. Fresh promoted Wasm,
KEEP/callback/timer gates and a matched full-workload measurement are qualified
separately; changing paths, catalogs and startup must not inherit old artifact
qualification by name alone. Detailed source/build receipts and experiment
history remain under `research/experiments/2026-10-20-minimal-upgrades/`.
