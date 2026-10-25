# Workflow canister

This crate is an installable canister with bounded, synchronous workflow-memory
operations. Its public methods are typed cdk-rsx endpoints in `src/lib.rs`.
The build generates `target/ic-apps/workflow-vN.wire.json` from those declarations. Shared controller guards run before decoding.
The example implements bounded memory operations; scheduling is outside this
application's domain layer.

The canister uses one Store spanning retained and stable memory. The marker in `src/root/mod.rs` generates installation and upgrade hooks
for its one retained actor root. In `src/root/memory/v1.rs`, the root owns the workflow module
through an opaque versioned handle:

```rust
workflows: Workflow::new(tx, Storage::Stable)?,
```

The module handle is ordinary persisted data inside the root. It carries the
child's identity; no module name, memory-region number, or separate root lookup
is needed. The workflow module owns the execution map. Each execution contains
an input blob, a node map, a ready queue, and a bounded history ring.

The Workflows service receives its own memory handle at startup. Its methods
operate directly on that identity: `root::with(|app| app.advance(id))`.
The service's `self.memory.create` construction scope restores its saved stable
placement, including later admissions after reopening or upgrading. Existing
handles keep their placement. All service calls in one root scope share a write frame.

The root marker uses `bindings = Workflows` and constructs the service from the
installed child handle. No manual exports, decoding or architecture cfgs are
needed. Generated hooks install/convert the root and rebuild transient services.
The graph requires a keep-memory upgrade because its root and allocation metadata
are retained. Workflow state remains stable. Its complete contract lives in
[src/workflows/memory/v1.rs](src/workflows/memory/v1.rs).

From the `ver1` directory, run the native behavioral and placement tests with:

```sh
source tools/env.sh
cargo test -p workflow-canister
```

`./tools/run-examples.sh` builds all four example canisters and the async
qualification fixture, then installs, calls and upgrades them in PocketIC.
`workflow` verifies admission, progress, bounded history, saved data across a
changed binary, and further progress after upgrade.
