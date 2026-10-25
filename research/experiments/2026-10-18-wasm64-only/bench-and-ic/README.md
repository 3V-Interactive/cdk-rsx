# Wasm64-only benchmark and application qualification

RSX canister builders and harnesses now require wasm64. There is no target
selector or alternate RSX32 profile. Final artifact checks still establish the
actual memory width. The generic benchmark inspector and observer retain memory32
encoding only for independent upstream IC CDK comparison controls.

These receipts qualify the frozen changes over `2b283f1`; [source.patch](source.patch)
records the dirty implementation tree, and the application/benchmark input
inventories identify the exact measured sources. All builds use the pinned
nightly compiler and PocketIC 16.0.0. No source changes occurred during either
campaign. Generated Wasms and build caches are excluded; artifact hashes,
profiles, observer preservation proofs and reproducible build commands remain.

| Check | Result |
|---|---|
| Fresh application artifacts | 10 wasm64 V1/V2 Wasms; exact Candid/profile checks |
| Application lifecycle | Four apps plus cross-subnet async fixture passed |
| Broad Map smoke | 184 cases, 184 updates, retained/stable placements, N=100 |
| Original/observed endpoint identity | 184 exact case checks |
| Compared with prior wasm64 N=100 | All 184 whole/body/inner/no-op counts identical |
| Compared cycle debits and memory | All 184 cycle debits and before/after snapshots identical |
| Process cleanup | Application server stopped; benchmark workers/servers reaped |

The [application report](apps/report.json) covers ordinary install and changed-Wasm
KEEP upgrades, Shop's explicit root/inventory conversion, latest writes, query
growth discard, both-arena trap rollback, real callbacks and competing ingress,
64 callback-trap cleanups, timers, and the upgrade drain boundary. Its before/after
source inventories contain 383 entries. This run does not repeat the separate
large raw-memory/DTS campaign.

The [benchmark raw receipt](bench/api.json.gz) preserves all 581 fingerprinted
inputs, artifact hashes and complete endpoint observation intervals. Its
[summary](bench/summary.csv), [per-trial measurements](bench/samples.csv), and
[baseline comparison](comparison.json) distinguish complete synchronous endpoint
instructions from body/inner components and observed cycle prices. The whole
counter includes the small observer/precharged-tail cost and excludes
scheduler-only accounting. A no-op precedes every measured sequence; diagnostics
stay outside it. No no-op subtraction is used.

The baseline is the wasm64 Map subset of
`bench/results/2026-10-18-150700/merged/api.json.gz`. Work counts, methods and oracles
match. This is one trial of 100-record Maps, qualifying the platform simplification
and measurement plumbing; it is not a new performance optimization campaign or a
rerun of the entire collection matrix. The former wasm32 packet is not used as
a performance baseline.

Reproduce from the frozen source tree with the pinned environment:

```sh
export CARGO_TARGET_DIR="$PWD/bench/target" TMPDIR="$PWD/tmp/p64-only"
bash ver1/tools/wasm-retain/build-apps.sh
source ver1/tools/env.sh
cargo build --locked --release --manifest-path ver1/tests/apps/Cargo.toml \
  --bin cdk-rsx-app-tests --target "$ICRUSTMEM_HOST_TARGET"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-app-tests"
BENCH_KINDS=map BENCH_SIZES=100 BENCH_TRIALS=1 BENCH_JOBS=2 bash bench/run.sh
```

[Host checks](host-checks.json) also cover all changed drivers, RSX memory32
rejection while preserving upstream inspection, artifact reuse, report and merge
validation. The [independent review](../ic-review.md) records the separate source and
receipt audit.
