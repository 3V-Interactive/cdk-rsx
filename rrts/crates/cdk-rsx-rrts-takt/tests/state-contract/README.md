# Focused Takt stable-state checks

This standalone package compiles the actual Takt memory and DTO source against
the scoped Reactor crate. Its six native tests cover the compiled module carrier,
stable sharing, exact request metadata, optional projections, borrow exclusion
and forgotten-guard accounting. The fixture compiles the production module tree,
so its existing unit tests also run alongside these six checks.

Persisted records use fixed-size `Codec` fields and stable collection handles.
The native module tree retains only opaque stable block descriptors and child
anchors. Shared payloads and nested collections own their stable allocations;
decoded rows and immutable payload caches are transient. A second durable shared
edge requires `share()`, and displaced owning values are explicitly retired.
Ordinary snapshot drops do not free persisted children.

Cell reads and edits participate in scoped loans. Conflicting aliases return a
borrow error; a forgotten guard traps at frame finalization. Each native failure
case discards its quarantined actor on its own test thread. These cases do not
simulate IC rollback or resume a partially changed native arena.

From the repository root, source the pinned compiler environment and select an
exclusive target directory:

```sh
source tools/env.sh
export CARGO_TARGET_DIR=/absolute/path/to/an/exclusive/target
cargo test --locked --offline --manifest-path rrts/Cargo.toml -p cdk-rsx-rrts-takt
cargo test --locked --offline --lib --manifest-path rrts/crates/cdk-rsx-rrts-takt/tests/state-contract/Cargo.toml
```

These negative examples must fail compilation. `query-write` requires a write
Scope but receives ReadScope; `guard-escape` attempts to return a scoped borrow:

```sh
cargo check --locked --offline --manifest-path rrts/crates/cdk-rsx-rrts-takt/tests/state-contract/Cargo.toml --example query-write
cargo check --locked --offline --manifest-path rrts/crates/cdk-rsx-rrts-takt/tests/state-contract/Cargo.toml --example guard-escape
```

Use `--lib` for the positive standalone tests because Cargo's default test command
also checks the intentionally invalid examples. Native type and loan checks do
not qualify Wasm startup, IC rollback, callback cleanup or KEEP upgrades. Those
require the separately built actual Wasm lifecycle fixtures, including the stable
Cell and collection-owner probes recorded in the stable-runtime experiment.
