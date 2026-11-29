# Hylix Quickstart

A single stable counter under one typed Store root. The public `get` query
reads the counter, and the controller can change it with `set`.

The root owns the one stable-memory provider. Install formats its arena and
attaches the private counter. The generated lifecycle drops the transient
service graph before KEEP. Restore reopens the arena using the same physical
contract and binds the existing owner. The owner holds the `MemoryKey`, uses
`hylix::create` inside its constructor, and lends encoded record access through
the generated Hylix binding within each actor frame.
[Root lifecycle](src/root/mod.rs) · [Counter memory](src/counter/memory/v1.rs) ·
[Counter service](src/counter/mod.rs)

## Run from a release

Follow the release build with `example=hylix-quickstart`. Set `POCKET_IC_BIN`
to the executable in the bundle's runtime pin and run the installed example
using the same `sdk` and `run` variables.
[Release build](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#build-quickstart)

```sh
npm ci --ignore-scripts --prefix "$sdk/tools/pocketic-quickstart"
node "$sdk/tools/pocketic-quickstart/hylix-quickstart/run.mjs" \
  --artifact="$run/artifacts/hylix-quickstart" \
  --pocket-ic="$POCKET_IC_BIN" --result="$run/result.json"
```

The generated client installs the example, writes a nonzero counter, and
checks that reads and refused updates leave the stable image unchanged. It
upgrades the populated canister using the same prepared image with KEEP,
reads the retained counter and accepts a fresh write. The module catalog and
attachment metadata also depend on retained memory.
[Store upgrade rules](../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)

## Run from the checkout

From the repository root, use the canonical builder with `--manifest-path
tests/Cargo.toml --package hylix-quickstart-canister`. Install the locked host
dependencies under `tests/pocketic`, then invoke
`tests/pocketic/hylix-quickstart/run.mjs` with the prepared artifact stem,
the pinned PocketIC executable and a fresh result path.

For owner conversion and rollback exercises, use the broader
[Hylix lifecycle probe](../hylix-probe/README.md).
