# NativeMap discard: correct mechanism, weak ordinary-workflow result

**Hold this runtime candidate; no IC build is justified.** Skipping an unused
private-head lift preserves behavior and owning removal, but the matched native
engine screen has mixed results. Five SDK and 52 focused Takt tests pass. This
is independent of the reviewed completed-mailbox fence change, projection,
status-owned-node layout and tiny-vector experiments.

## Small generic API, unchanged owning algorithm

Adapter commit `e7d5d12ec274668635cfb06a1502ccb09c49ce3b` adds
NativeMap::discard and its mutable scoped view. It returns whether the key was
present and calls the existing IndirectMap::remove inside the same mutation
boundary. It omits only Native::lift and destruction of the reconstructed
domain value. The old remove API still materializes its return and preserves
custom lift errors/effects/destruction. No private removal algorithm is copied.

Takt commit `50c7c7ec287012239c47f81232d447b271680e7a` substitutes discard at
the two complete_saved node removals and terminal forget's execution removal.
These private derived records have no user Drop or application Data/Error lift:
their payload fields are opaque ValueSlots. The node was already loaded for
completion, and forget already loaded the execution. Private valid-slot tag
invariants make the omitted reconstruction redundant for these callers.

Full slot reading, exact owning-reference multiplicities, index removal,
reference release, private-slot freeing, revision and scope finalization remain
in the same IndirectMap path. The return remains ignored and all three storage
Result propagation points remain. There is no layout, allocation policy,
public workflow behavior or physical-handler lifetime change.

Read-only source review `72805b07`,
`rrt/research/native-map-discard-source-review-2026-10-19.md`, finds no blocker
and pins the source separately from native evidence. It makes no IC forecast.

## Focused behavior

Five NativeMap tests pass. New assertions contrast old remove's custom lift and
Drop with discard invoking neither, cover missing keys, and retain a 64KiB
Cell-fallback payload shared between entries plus triple dynamic aliases. They
verify exact inbound multiplicities, zero-count detach/reattach within one
scope, unchanged surviving bytes, stale transient aliases after disposal, and
bounded cleanup returning to the initial live-resource count. Existing custom
lowering reentry and larger dynamic fallback tests also pass. Build time is
13.72s and execution 0.01s.

Takt's five library, 45 engine and two Reactor-address tests pass, zero failures
or ignored tests. They include branches/joins, expiry with physical handlers,
late callbacks, exact durable addresses, recovery, history and typed migration.
Build time is 70s; execution is under 0.03s. No unchanged broad SDK suite or IC
lifecycle build ran for this unselected candidate.

## Matched native screen

Selected-main base is `9b51a378b8582098145b070f912345f90d2d1527`. Control
`edbcb837023b6eb8670a000ed3c4557d678d94b9` changes only the research harness
lock to the qualified const-SHA dependency and allows longer parallel fixture
arguments. Baseline and candidate use the same harness/compiler/features. The
runtime source delta is exactly the adapter and three engine calls; the third
changed file is the SDK test. No instrumented materialization or projection
code is linked.

Both binaries are frozen per source using Cargo's emitted executable paths and
SHA-256. Committed source identity and 409-input snapshots are verified after
builds and before/after execution, with content/checksum freshness enabled and
one exclusive native target. The
baseline build took 57.86s; candidate build took 70s. Build time is separate
from the 1.597s total native execution runner.

Replay after building/copying the two frozen artifacts as described in their
source receipts:

```sh
source ver1/tools/env.sh
export CARGO_TARGET_DIR=/path/to/exclusive/native-target
cargo build --manifest-path rrt/research/experiments/native-head-engine/Cargo.toml --release --locked --offline -j4 --bins --message-format=json
python3 rrt/research/experiments/native-head-engine/run-discard.py --root /path/to/checkout
```

There are 30 fresh processes, five alternating pairs for each profile. Serial
cases cover scalar, external-byte inline Data and full-array Cell fallback,
each in control and Local mode. The single-execution profile aggregates 16
fresh fixture trials per process to avoid relying on one very short sample.
Parallel uses the existing real four-branch Medium workflow, 64 executions and
three rounds. Exact replay arguments are retained in runs.json.

| Profile | Paired work ratio | Paired work + cleanup ratio | Median control work |
| --- | ---: | ---: | ---: |
| Serial N1, 16 trials | 0.95881 | 0.95935 | 9.094ms |
| Serial N128 | 1.02538 | 1.02574 | 55.693ms |
| Four-branch parallel N64 | 0.99711 | 0.99733 | 45.166ms |

Ratios are candidate/control medians of five paired ratios, not independent
median ratios. Individual pairs vary substantially: serial N128 total work
ratios range 0.96477–1.10913 and parallel 0.96882–1.03905. The medium Local N128
case has median 1.12501; it is preserved with the other mixed/regressing cases.
The positive singleton median is not an overall performance pass.

All 1,030 raw rows have identical non-timing columns between their paired
binaries: admitted/completed work, commands, expiry work, reclaim units and all
recorded resource/backing counters. Each fixture asserts exact retained input
and output, zero runtime tails and final bounded root cleanup. This is an
ordinary native engine fixture, not a complete Fourcans/Chat app workload or
IC instruction/throughput measurement.

Successful generated workflows commonly remove a final Succeed node after
advance_saved cleared its task. The omitted lift therefore reconstructs private
metadata/tokens rather than Data buffers; the compiler may already eliminate
unused copies. No assembly or IC evidence attributes the small mixed timing
deltas to particular instructions. Keep the generic mechanism and its source
proof as research, with runtime unselected; no combined fence/discard IC build
should follow these results.

Compact [source receipts, raw CSV and logs](experiments/native-head-engine/evidence/discard/index.json)
preserve commands, immutable artifacts' identities, all pairs and the decision.
