# Independent closed-native-root Heavy16 review

**PASS for the matched Heavy16 measurement and the declared narrow lifecycle.**
The closed native root completes Heavy16 in **121,860,888,188 instructions**,
**15.81% fewer than current Motoko** and **68.47% fewer than ordinary af2 RSX**.
It takes 51 complete rounds versus Motoko's 47. This meets the instruction target
for this experiment; it does not supply a general versioned root-upgrade contract.

Frozen source `23b38be169ec285b33720481f191522bb858b74e`; canonical Wasm
`f627e1f51b62a0f010419e3ebb41500306a83a1cf53565a3d4f5a9303427bf39`.
The generated public Wire descriptor and all seven mapped Fourcans workflow
JSONs match af2 exactly. No diagnostic feature is enabled. The custom build
manifest records 50.8683s for its interface/Wasm/transform stage; the Heavy16 run
takes 139.5356s. These build timings have different stage coverage from the
ordinary coordinator and are not a build-speed comparison.

| Complete ordinary Heavy16 | af2 RSX | Current Motoko | Closed native root |
| --- | ---: | ---: | ---: |
| Instructions | 386,486,115,834 | 144,741,895,464 | 121,860,888,188 |
| Included heap-page charges | 69,843,600,000 | 73,756,800,000 | 78,928,480,000 |
| Remaining instruction charges | 316,642,515,834 | 70,985,095,464 | 42,932,408,188 |
| Complete rounds / simulated time | 64 / 38.4s | 47 / 28.2s | 51 / 30.6s |
| Workflow latency p50 / p95 / max | 19.8 / 27.6 / 31.2s | 4.8 / 10.8 / 19.8s | 4.8 / 13.2 / 20.4s |
| Peer batches | 2,396 | 2,325 | 2,385 |
| Fleet logical Wasm capacity | 656,867,328 B | 3,221,225,472 B | 283,574,272 B |
| Fleet logical stable capacity | 1,048,576 B | 150,994,944 B | 0 B |
| Observed cycles | 954,051,204,740 | 494,844,370,216 | 425,043,188,376 |

The native root saves 22,881,007,276 instructions against Motoko while incurring
5,171,680,000 more included heap-page charges. Its remaining charges are
28,052,687,276 lower. Those remaining charges still include system APIs, copying,
allocation and runtime work; they are not pure CPU. Whole-run endpoint throughput
is 5,882.4/s versus Motoko's 6,383.0/s. Grown capacity is not resident RAM or live
payload. These are single matched runs with different execution packing.

The [independent audit](minimal-audit.json) verifies all 44,238 raw rows, their
compressed/raw hashes, every per-file/fleet primary and complete total, range
bounds, dirty subsets and each `80000*(access64+dirty64)` heap charge. Its 25,016
finished replicated entries include the complete workload. Primary and complete
totals coincide: the unchanged normal-tail harness observes all certified tips
already at 1724 and no pending work, advances zero rounds and records identical
before/after states, balances and time. The auditor proves these zero-tail facts
explicitly. No collector or forced flush replaces ordinary maintenance.

Exactly 18,000 roots and 1,200 children complete, with 594,000 visits,
202,800 attempts, 180,000 deliveries, 360,000 accepted frames and 27,600 blocks.
All 1,024 sampled canonical blocks and sixteen final certified tips pass. Saved
retry bytes match. There are no rejected starts, reoffered frames, observed
errors/traps, pending workflow/transport/callback/permit/runnable state or reported
reclamation debt. Result SHA256:
`da17a1e8777eb0b9aa03bb8d8ac09aac7cad9a001299c96b61f05e2c9aa5072d`.

The runtime replaces general Store object/edge machinery with private typed
module states and native collections retained under one closed root. It preserves
root service composition and rebuilds transient bindings after startup. The
[build archive](minimal-build) contains the original hash-only source list and
manifest plus a post-build exact-source archive: all 546 files were read from
the frozen commit and individually checked against the original build-guarded
hashes and sizes. The auditor validates that relationship and the raw-artifact
digest recorded by canonical `cdk-rsx-wasm` metadata. It labels this as rewritten
source rather than asserting that the old SDK/Takt/Reactor implementations match.

The [actual Fourcans lifecycle report](minimal-lifecycle/fourcans-keep.json),
bound to the same `f627e1f5` artifact, passes full-drain KEEP with composed roots,
history, replay evidence, counters, peers and metrics intact; fresh Heavy work
then succeeds. KEEP with an unfinished timed workflow rejects, preserves that
workflow and its original continuation, and succeeds after it drains. The exact
[smoke script](minimal-lifecycle/fourcans-smoke.mjs) is hash-checked against its
report. The separate [arena IC probe](minimal-lifecycle/arena-keep-rollback.json)
passes native Vec/Map/queue/Rc alias preservation, post-KEEP allocation/free/reuse,
late update-trap allocator/state rollback, another KEEP afterward, and atomic
rejection of a changed raw artifact. Its canonical transformer binary matches the
Fourcans build's transformer. Native tests support ordinary behavior; the archived
native receipt's original pending-IC field predates these actual reports.

These are explicit limitations, not guarantees established by the benchmark:

* KEEP accepts the identical raw artifact only; even a changed executable with
  apparently equal outer layouts rejects. Native Rust container layout is not a
  frozen ABI, and typed cross-version root conversion is absent.
* KEEP requires all business and transport work to drain. It does not restore
  in-flight workflow/callback state across upgrade; rejecting pending work is
  narrower than the general SDK's supported lifecycle.
* The retained allocator also owns transient allocations. Unreachable old
  services/callback/runtime allocations leak across KEEP, so repeated upgrades
  do not have a bounded transient-memory guarantee.
* This is a closed static module graph. Dynamic detach, general Store ownership
  lifetimes and arbitrary versioned schema upgrades are not supplied.

The artifact is therefore a useful measured architecture prototype, rather than
a drop-in qualified replacement for the general SDK. Equal successful counters,
unchanged graphs and these focused lifecycle probes do not prove arbitrary-input
behavioral equivalence or eliminate the omitted lifetime/upgrade work.

Replay the existing trusted-loader auditor without Cargo or the original worktree:

```sh
node research/experiments/2026-10-20-compute-reset/scheduler-audit.mjs \
  research/experiments/2026-10-19-page-locality/runs/rrt-minimal-runtime-500m-complete \
  research/experiments/2026-10-20-compute-reset/minimal-build
```

Finished-entry tracing excludes aborted DTS attempts and scheduler-only round
accounting, as in both controls. Pinned server `1fc9e6f5` is common to all runs;
its correspondence to local IC source remains user-reported. The isolated
scheduler/region/native-table deltas cannot be added to this rewritten runtime.
