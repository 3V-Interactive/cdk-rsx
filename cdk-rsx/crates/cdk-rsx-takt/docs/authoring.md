# Author Takt workflows in Rust

Takt compiles `.takt.json` graphs into typed Rust. JSON owns stages,
connections, policies and operation references. Each workflow's handwritten
`memory/vN.rs` owns its complete persisted payloads, error, carrier and memory
contract. Generation supplies typed ports and wiring without a runtime registry.

The tools bundle includes `examples/rrt-chat`. It attaches its generated send
workflow to Reactor's shared scheduler and uses a scoped definition during
driver turns.
[Chat example](../../../../tests/canisters/rrt-chat/README.md)

## Keep the inputs together

```text
src/workflows/local/
  local.takt.json
  mod.rs
  memory/{mod.rs,v1.rs}
  rules.rs
  operations.rs
```

Add `#[derive(cdk_rsx_takt::Progress)]` alongside the carrier's existing storage
derives in `memory/v1.rs`. Each stage is a tuple variant with exactly one payload:

```rust
#[derive(cdk_rsx_takt::Progress)]
pub enum Progress {
    Request(Request),
    Reply(Reply),
}
```

The derive adds compile-time payload metadata and preserves the enum's layout
and discriminants. Keep the complete engine-specific storage declarations,
`PayloadContract` implementations and payload bounds in the handwritten version.
See the [Nyxus example](../../../../benches/rrt/canister/src/workflows/parallel/memory/v1.rs).
`memory/mod.rs` selects `pub mod v1; pub use v1 as current;` for current consumers.
JSON selects the concrete version containing the enum and its derive metadata.

A graph lists stage names and declares operation ports directly:

```json
{
  "FormatVersion": 1,
  "Workflow": {"Id": "local", "Version": 1},
  "Modules": {"M": "./memory/v1", "R": "./Rules", "O": "./Operations"},
  "Types": {"Memory": "M.Memory", "Data": "M.Progress", "Error": "M.Error", "Operations": "O.Operations"},
  "Progress": ["Request", "Reply"],
  "StartAt": "Run",
  "States": {
    "Run": {"Type": "Local", "Operation": "ops.run", "Input": "Request", "Output": "Reply", "Capabilities": ["Read"], "Next": "Done"},
    "Done": {"Type": "Succeed", "Input": "Reply"}
  }
}
```

Generated ports project the payload types from the selected enum; the compiler
checks that JSON lists exactly its stages. Implement `generated::Bindings` on
the application's Operations value. `Types.Operations` checks the declared name;
the concrete `Ops` used with `generated::Workflow` is checked through that trait.
Pure predicates and mappings belong in Rules, and individual effects belong in
Operations. The graph owns their sequence, retries and recovery.

For a `Local` node, `"Operation": "ops.run"` binds a `LocalOperation`
adapter returned by the generated `Bindings` method. The generator calls its
`run(context, value)`. `"Handler": "ops.run"` calls the bound handler
directly with the context and borrowed stage value. Both return
`Known<Output, Error>`. Choose the JSON form that matches your implementation.
[Installed local handler](../../../../tests/canisters/rrt-pending-local-probe/src/flow/flow.takt.json)

Give each parallel branch its own states and terminal paths. A branch can
contain a nested `Parallel`, whose branches have their own states. Reuse Rules
and Operations when branches need the same behavior. The generator rejects a
`Branches[].StartAt` that enters another branch's states.

## Register and include

In the application's `build.rs`:

```rust
use cdk_rsx_takt_generator::{build_workflows, workflow};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    build_workflows([workflow!("src/workflows/local/local.takt.json")])?;
    Ok(())
}
```

This build-only macro embeds the JSON with `include_str!`, so Cargo tracks its
contents. It infers `crate::workflows::local` from the document's parent path.
Relative module segments become Rust module names: `./memory/v1` selects
`crate::workflows::local::memory::v1`, `./Rules` selects `::rules`, and
`./Operations` selects `::operations`. Parent-relative paths are supported;
paths escaping the crate are rejected. Use `.scope("crate::jobs::local")` for
other layouts and `.module("Api", "crate::api")` to override a declared alias.

In `src/workflows/local/mod.rs`, the runtime macro supplies the generated module:

```rust
pub mod memory;
pub mod operations;
pub mod rules;
cdk_rsx_takt::workflow!("local");
```

`build_workflows` checks all graphs, bindings and output-name collisions before
replacing generated files in `OUT_DIR`. Keep generated Rust, source maps and
source descriptors under generator control. The [Chat build script](../../../../tests/canisters/rrt-chat/build.rs)
and [Fourcans registration](../../../../benches/rrt/canister/src/workflows/build.rs) show
single-graph and batch setup.

## Check and scaffold

Run from the repository root with a caller-owned Cargo target and the pinned
environment described in the [orchestration guide](../../../../docs/building.md):

```sh
source tools/env.sh
takt_gen() {
  cargo run --manifest-path cdk-rsx/Cargo.toml -p cdk-rsx-takt-generator \
    --bin takt-gen --locked --offline -- "$@"
}
takt_gen check tests/canisters/rrt-chat/src/workflows/send/send.takt.json
takt_gen check-project --manifest-path tests/canisters/rrt-chat/Cargo.toml -- --locked --offline
```

`check` validates JSON syntax, schema, references and graph structure. It cannot
resolve Rust symbols. `check-project` runs `cargo check`, including registered
generation, and maps generated-code diagnostics to the original JSON file,
line, column and pointer. Handwritten Rust diagnostics keep their source
locations. Arguments after `--` go to Cargo.

Write a new graph first, then draft its missing source files:

```sh
takt_gen scaffold tests/canisters/rrt-chat/src/workflows/notify/notify.takt.json \
  --scope crate::workflows::notify
```

Scaffolding writes beside that document and keeps every existing file. It drafts
module declarations, Rules imports and typed Operations method stubs. The
selected `memory/vN.rs` starts with an authoring `compile_error!`; write its
complete schema yourself. Required adapter types and participant contracts also
remain explicit authoring work. An explicit scope is needed here because the
repository-relative path begins with `tests/`; paths beginning with `src/` infer it.

Compilation checks names, carrier coverage and typed connections. Custom size
estimators must still be pure and truthful; type checking does not prove those
properties. Build and recovery tests remain necessary for behavior and durable
effects. Keep workflow definition versions, memory versions and the library's
memory version separate. [Workflow evolution](evolution.md)
