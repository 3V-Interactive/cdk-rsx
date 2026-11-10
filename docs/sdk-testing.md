# SDK tests

## Native and tooling checks

Use the [root test harness](testing.md) for a crate, suite or parallel PR gate.
For direct Cargo checks, run from the repository root with the pinned compiler
and an exclusively owned target directory:

```sh
source tools/env.sh
cargo fmt --manifest-path cdk-rsx/Cargo.toml --all -- --check
cargo metadata --manifest-path cdk-rsx/Cargo.toml --offline --locked --format-version=1
cargo test --manifest-path cdk-rsx/Cargo.toml --workspace --offline --locked
```

Use one owner per Cargo target directory and select a package with `-p` for
focused work. Inline tests and crate-local `tests/` directories stay with their
SDK owners. See, for example, [Store tests](../cdk-rsx/crates/cdk-rsx-store/tests),
[Hylix ownership conversion](../cdk-rsx/crates/cdk-rsx-collections/tests/hylix_named.rs)
and [Wasm preparation tests](../cdk-rsx/crates/cdk-rsx-wasm/tests).

The [application builder](building.md) creates a fresh native Wire descriptor,
builds the selected Wasm target and validates the prepared artifact. It records
the source closure, toolchain and artifact checksums. Native tests and static
artifact checks do not establish actual IC startup, rollback or KEEP behavior.

## Application lifecycle qualification

For startup or representation changes, test your application on a matching IC
target: install populated state, exercise its real methods, then upgrade with
KEEP and verify restoration. Test rejected source/layout contracts and trap
rollback as well as successful conversions. Supply the application's deployment
and client code; this checkout does not provide a universal canister runner.
See [upgrades](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#qualification) for the required ownership and lifecycle
boundaries.

For an SDK implementation or compiler change that preserves the persisted
invariant, use the [compatibility coordinator](compatibility.md). Its suites
pin scripts and inputs, require native and actual IC evidence, and publish no
active alias after failed tests. Old-to-new-to-old tests include writes by the
new implementation; a same-artifact KEEP run is not a substitute.

## Documentation checks

Run `python3 tools/check-docs.py` from the harness repository root after documentation
changes. Documentation-only edits need link and source-fact checks; they do not
require rerunning unchanged runtime tests.
