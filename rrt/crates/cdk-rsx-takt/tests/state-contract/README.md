# Focused Takt retained-state checks

This standalone package compiles the actual Takt memory and DTO source against
the scoped Reactor crate. Its six native tests cover the complete physical type
graph, retained sharing, exact request metadata, optional projections, borrow
exclusion and forgotten-guard accounting. The fixture compiles the production
module tree, so its existing unit tests also run alongside these six checks.

From the repository root, source the pinned compiler environment and select an
exclusive target directory:

```sh
source tools/env.sh
export CARGO_TARGET_DIR=/absolute/path/to/an/exclusive/target
cargo test --locked --offline --manifest-path rrt/Cargo.toml -p cdk-rsx-takt
cargo test --locked --offline --lib --manifest-path rrt/crates/cdk-rsx-takt/tests/state-contract/Cargo.toml
```

These negative examples must fail compilation. `query-write` requires a write
Scope but receives ReadScope; `guard-escape` attempts to return a scoped borrow:

```sh
cargo check --locked --offline --manifest-path rrt/crates/cdk-rsx-takt/tests/state-contract/Cargo.toml --example query-write
cargo check --locked --offline --manifest-path rrt/crates/cdk-rsx-takt/tests/state-contract/Cargo.toml --example guard-escape
```

Use `--lib` for the positive standalone tests because Cargo's default test command
also checks the intentionally invalid examples. Native physical-layout evidence
does not qualify Wasm startup, callback cleanup or upgrades; the arena and callback
canisters under `rrt/tests/` provide those separate integration fixtures.
