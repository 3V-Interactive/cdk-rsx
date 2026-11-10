# Factory tests

Run commands from the Newstack factory root. Source the pinned compiler environment;
it selects the native host target and enables checksum/content freshness:

```sh
source tools/env.sh
```

Use one active build owner per Cargo target directory. Select an isolated or
exclusively leased `CARGO_TARGET_DIR` before sourcing the environment when needed.
See [building](../cdk-rsx/docs/building.md) for artifact preparation and
[upgrades](../cdk-rsx/docs/upgrades.md) for lifecycle requirements.

## Native and tooling checks

The maintained product-and-fixture check entry point is:

```sh
bash tools/check-sdk.sh
```

It checks the SDK and `tests/Cargo.toml` fixture workspaces: formatting,
full locked offline metadata and native tests,
builder contracts (including concurrency), build environments, the Wire client
and SDK package boundaries. Independent Wire client compilation checks that
pointer-sized DTOs reject for the intended trait error and fixed-width DTOs
roundtrip extreme values. It does not build canister Wasm or run PocketIC.

Crate-local checks remain documented in [product testing](../cdk-rsx/docs/testing.md).
The [RRT benchmark](../bench/rrt/README.md) owns Heavy16 checks.

Additional focused tools are maintained outside the default SDK check:

| Command | Purpose |
| --- | --- |
| `python3 tests/tools/test-memory-authoring.py` | Compile independent clients; require intended privacy, ownership and contract rejection diagnostics |
| `python3 tests/tools/test-cargo-freshness.py` | Check dependency rebuilds after content changes across checkouts |
| `python3 tests/tools/test-source-policy.py --output /new/evidence/path --target-dir /leased/target` | Compare actual compiled policy outputs across checkout and in-place old-mtime edits: declared production helpers must change identity; unrelated modules, comments and test-only edits must preserve it |
| `python3 tests/tools/test-takt-build-freshness.py` | Rebuild registered Chat and Heavy16 graphs across same-size, older-mtime checkouts |
| `python3 tests/tools/test-local-upgrade-contract.py --output tests/tmp/local-contract` | Compile admitted and rejected local-work KEEP contracts |
| [regenerate-takt-fixtures.py](../tests/tools/regenerate-takt-fixtures.py) | Check or regenerate fixture Rust with the canonical compiled Takt generator |
| `python3 tests/tools/test-wasm-symbolize.py` | Check source-bundle validation and Wasm/DWARF address mapping |

Some focused tools invoke Cargo themselves. Keep the pinned environment and
target lease in effect; do not mistake an unrelated compile failure for the
expected negative test result.

## Host harness checks

Install the factory host package's committed dependencies before running its
JavaScript checks or IC runners:

```sh
npm ci --ignore-scripts --prefix tests/pocketic
npm --prefix tests/pocketic test
```

These tests check single-submission ticks, instruction profiles and native memory
trace archives. They do not exercise actors. Newstack owns the Chat test and RRT benchmark packages
and their pinned clients.

## Actual IC lifecycle checks

Set the qualified PocketIC executable explicitly, then build and exercise the
current Quickstart, Shop and Async Probe canisters:

```sh
export POCKET_IC_BIN=/absolute/path/to/qualified/pocket-ic
bash tests/tools/run-examples.sh \
  "$PWD/tests/tmp/testing/sdk-artifacts" \
  "$PWD/tests/tmp/testing/sdk-results"
```

The script uses the canonical builder and
[`sdk-lifecycle.mjs`](../tests/pocketic/sdk-lifecycle.mjs). It verifies typed public
operations, nested module state, an actual awaited call, update-trap rollback,
drained KEEP and fresh calls after restoration. Use a fresh results directory;
the runner verifies artifact receipts and writes results under `tests/tmp`.
Factory fixture runners take this factory root as `--source-root`. Orchestration
fixture runners use the same source root and keep output under `tests/tmp`.

Choose additional lifecycle fixtures according to the change:

| Change | Current fixture and runner |
| --- | --- |
| Root admission, declared predecessor and restore failure | [Root authoring probe](../tests/canisters/root-authoring-probe/) with [`root-authoring-lifecycle.mjs`](../tests/pocketic/root-authoring-lifecycle.mjs) |
| Registered transient teardown and Runtime recovery | Root authoring probe with [`transient-recovery.mjs`](../tests/pocketic/transient-recovery.mjs) |
| Committed Store directory retirement, KEEP and bounded refill | [Shop](../tests/canisters/shop/README.md) with [`store-directory-lifecycle.mjs`](../tests/pocketic/store-directory-lifecycle.mjs); public business keys/values, not opaque Store slots |
| Minima and Hylix sharing one physical stable provider through KEEP and rollback | [Engine composition probe](../tests/canisters/engine-composition-probe/README.md) with [`engine-composition-lifecycle.mjs`](../tests/pocketic/engine-composition-lifecycle.mjs) |
| Sparse wasm32 growth, allocation at the address cap, rollback and KEEP | [Memory limit probe](../tests/canisters/memory-limit-probe/) with [`memory-limit-lifecycle.mjs`](../tests/pocketic/memory-limit-lifecycle.mjs) |
| Hylix records, interpretation rejection and stable rollback | [Hylix probe](../tests/canisters/hylix-probe/) with [`hylix-lifecycle.mjs`](../tests/pocketic/hylix-lifecycle.mjs) |
| Hylix owner transfer and consuming map conversion | Hylix probe with [`hylix-ownership.mjs`](../tests/pocketic/hylix-ownership.mjs) |
| Nested native conversion and allocator rollback | [RRT arena probe](../tests/canisters/rrt-arena-probe/README.md) with [`arena-lifecycle.mjs`](../tests/pocketic/arena-lifecycle.mjs) |
| Callback traps and physical timer cancellation | [RRT callback probe](../tests/canisters/rrt-callback-probe/README.md) with [`callback-safety.mjs`](../tests/pocketic/callback-safety.mjs) and [`timer-cancellation.mjs`](../tests/pocketic/timer-cancellation.mjs) |
| Pending local work, future readers and cold graph conversion | [Pending-local](../tests/canisters/rrt-pending-local-probe/), [reader-upgrade](../tests/canisters/rrt-reader-upgrade-probe/README.md) and [cold-migration](../tests/canisters/rrt-cold-migration-probe/README.md) probes with corresponding `tests/pocketic/*-lifecycle.mjs` runners |
| Exact Minima graphs and persisted cursor KEEP | [Minima graph fixture](../bench/minima-graph/README.md) with its [`run.mjs`](../bench/minima-graph/run.mjs) |
| Direct native graph ownership, KEEP and rollback | [Nyxus graph fixture](../bench/nyxus-graph/README.md) with its [`run.mjs`](../bench/nyxus-graph/run.mjs) |
| External Candid cache teardown, late destructor use and KEEP rollback | [Candid probe](../tests/canisters/candid-probe/) with [`candid-lifecycle.mjs`](../tests/pocketic/candid-lifecycle.mjs) |

Build each fixture's declared feature variants with its canonical builder. The
runners' argument declarations specify required artifact stems/directories;
negative variants are intentional contract or rollback cases. Keep source root,
qualified server, pinned clients and selected artifacts explicit. Inspect the
fixture's assertions before extending a qualification claim.

Historical fixture reports remain evidence for their recorded artifacts; they
are not current commands. Current performance results live in
[benchmark records](../research/benchmarks/README.md); performance methodology
belongs in [profiling](../cdk-rsx/docs/profiling.md).
