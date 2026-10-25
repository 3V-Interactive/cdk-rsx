# Matched rooted mo:fast comparison after typed-object integration

All **432 observations** passed: 144 cases with three exact counter repetitions.
The workload and counter boundaries are unchanged from the
[original PocketIC-16 cohort](../../../experiments/next/matched-mofast/README.md).
The exact original Motoko Wasm is retained; four RSX Map/Deque Wasms come from
the newly built production bench artifacts. See [TABLES.md](TABLES.md),
[results.json](results.json) and [verification.json](verification.json).

`build.json` binds the exact Wasms, benchmark source manifest, toolchain and full
333-file production source snapshot. The prepared runner uses a distinct package
and executable name; `runner.bin` is the exact executed binary. Sources, lockfile
and logs are archived. Counters are endpoint body and inner-loop deltas, not
whole-call execution accounting. Body timing includes the RSX root scope;
request/reply Candid and subsequent runtime work are outside the intervals.

Setup is committed separately. Each point restores the populated snapshot;
100/10,000/100,000 populations and 1/32/64-operation messages match the original
cohort. Full setup contents and each operation's results/length are checked.
Snapshot restoration does not imply physical host coldness.

## Harness corrections recorded transparently

The first launch failed before creating a subnet because a long `TMPDIR` exceeded
UNIX-socket path limits. `first-launch-path-error.log` preserves that failure.
Subsequently Cargo reused the old same-named runner from its shared target, whose
compiled manifest directory pointed to the original cohort. It replayed the old
artifacts. This was detected from missing new results and old artifact/counter
values; those observations were not accepted as candidate results. The replay
finished with **every original final-manifest hash exactly unchanged**, including
the original results JSON. `old-cached-runner-replay.log` and
`runner-cache-incident.json` record the diagnosis and verification.

The distinct `typed-rooted-matched-runner` was then compiled, its embedded new
manifest path was checked before running, and the resulting report records the
new executable, current artifact and source hashes. These are the 432 candidate
observations linked above.

## Reproduction

Use a short in-repository temporary directory for PocketIC sockets:

```sh
source ver1/tools/env.sh
export CARGO_TARGET_DIR="$PWD/bench/target"
export TMPDIR="$PWD/ver1/tmp/matched-typed"
mkdir -p "$TMPDIR"
cargo build --locked --release \
  --manifest-path research/artifacts/2026-10-16-typed-rooted-production/matched-mofast/runner/Cargo.toml \
  --bin typed-rooted-matched-runner
bench/target/x86_64-unknown-linux-gnu/release/typed-rooted-matched-runner
python3 research/artifacts/2026-10-16-typed-rooted-production/matched-mofast/report.py
```

Copy the evidence directory before collecting another revision; this completed
cohort is immutable evidence, not a supported legacy runtime.
