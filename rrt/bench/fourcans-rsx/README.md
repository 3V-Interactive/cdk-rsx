# Matched Fourcans host runner

The production application is `rrt/bench/fourcans`, package
`rrt-fourcans-canister`. This directory owns the matched PocketIC workload,
exact-work assertions, typed block/certificate checks and trace collection.
The current public endpoints, Reactor messages and Rechain blocks use bounded
IC Wire. A native verifier checks sampled block payloads against the actual
application contract; JavaScript checks V3 BLAKE3 body commitments and header chains independently with
pinned `@noble/hashes` 1.8.0 and verifies protocol SHA-256 certificate trees with
the IC agent. RRT Rechain advertises `blake3-header-body-v3`; its canonical header
encoder comes from each selected artifact's generated Wire interface. Source and
artifact integrity receipts keep SHA-256. The
[V3 qualification](../../../research/benchmarks/heavy16/bench-2026-10-29-rechain-record-hooks.md)
records +3.22% replicated instructions and unchanged simulated latency/capacity
for its pinned artifact. Later source changes require fresh qualification.

Build and run from the repository root with a qualified PocketIC executable:

```sh
source tools/env.sh
export POCKET_IC_BIN=/absolute/path/to/pocket-ic
python3 rrt/tools/build.py --app fourcans \
  --output rrt/tmp/fourcans-build --target-dir "$CARGO_TARGET_DIR" \
  --pocket-ic "$POCKET_IC_BIN"
python3 rrt/tools/run-heavy.py --artifact rrt/tmp/fourcans-build \
  --output rrt/tmp/fourcans-heavy16
node rrt/tools/fourcans-lifecycle.mjs \
  --artifact="$PWD/rrt/tmp/fourcans-build" \
  --output="$PWD/rrt/tmp/fourcans-lifecycle"
```

Use fresh artifact and result directories. The canonical builder pins the local
compiler, locked offline dependency graph, exact source archive, fresh native
Wire descriptor, typed-root transform and final Wire/export checks. The RRT
packager builds the actual typed block verifier and pins its executable, the
PocketIC binary and all canonical outputs. `rrt/tools/package.py` can finish an
existing canonical SDK artifact without recompiling its canister.

`run-heavy.py` fixes the qualification workload at sixteen same-subnet canisters,
thirty 600 ms arrival rounds, 1,000 roots/second, batch 1024/1.9 MB, a 500M
instruction budget, concurrency 4096 and callbacks 40. It preserves ordinary
replica limits and DTS, source guards, complete native traces and the scheduled
publication/maintenance tail. `audit-heavy.mjs` checks seven frozen graph hashes,
exact work, all queues drained, certified tips, trace hashes/page charges and
latency/memory totals. See the committed
[promotion qualification](../../../research/experiments/rrt/qualification/native-promotion-2026-10-20/heavy16/README.md).

The maintained runner and auditor also accept current HRRT heap artifacts. Their
exact-work, certificate, graph and full-trace checks match the persistent runs;
heap results explicitly have no Store reclamation or upgrade contract. Select a
frozen benchmark checkout with `--source-root`; an exported copy uses
`--source-revision <40hex>` for explicit provenance, without invented Git metadata.
Source and byte guards still bind the actual inputs. The runner pins its own auditor
and helper alongside that checkout's host, so baseline and candidate can use
their respective block-hash verifiers without modifying either source tree.

The general `bench/benchmark.mjs` entrypoint still accepts explicit matched
settings for research. Its `instruction-profile` feature snapshots provide
nested phase attribution; counters overlap and instrumentation has a cost.
Use separately built diagnostic artifacts. Native server tracing observes the
ordinary artifact without adding Wasm probes. Page instrumentation is a separate
calibration tool. No obsolete Wasm observer or historical artifact packager is
part of the current build path.

Ingress returns a durable queued-request receipt. Admission starts workflow,
scheduled-delay and replay-expiry clocks; saved receipt time supports queue
latency. Admitted retries keep their original identity, bytes and timestamps.
The maintenance tail submits no forced collector calls. It waits for transport,
workflow and Store readiness to drain and for every final block to be certified.
Management memory snapshots happen outside the measured feeder/tail.

Install host dependencies with `npm ci --ignore-scripts` in this directory and
`../chat-rsx`. Run `npm test` for host checks. `npm run correctness` runs actor
behavior tests against an explicitly selected artifact. Runtime scripts use Bun.
The shared PicJS 0.16.1 adapter keeps owned instances under ignored `rrt/tmp`;
`RRT_PIC_SERVER_URL` selects an existing qualified server. For deep worktrees,
`RRT_PIC_STATE_DIR` can select a short repository-local server-state path.

Rust has no Motoko RTS/GC counters; unavailable metrics stay null. Finished
native traces count page charges once and report query/inspection separately;
they do not include aborted DTS attempts or replica scheduler-only work.
Simulated throughput is not a mainnet prediction. Grown linear-memory capacity
is not live payload or resident RAM. Historical controlled source, receipts and
comparisons retain their own original formats and stated scope.

## Protocol comparison

Wire is the default for this workload. To build the Tripwire workload variant,
pass `--features tripwire-workload` to `rrt/tools/build.py` and use its generated
manifest/layouts with the same host runner. The artifact guard requires matching
features; it never tries another decoder. Use a fresh canister population for
each format. [The recorded comparison](../../../research/benchmarks/heavy16/bench-2026-10-29-tripwire-round2.md)
keeps source/artifact identities, full-workload costs and rejected experiments.
