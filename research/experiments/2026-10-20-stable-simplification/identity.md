# Takt ownership identities and selected stable fields

Code source `2ccdd5e429abb9cbbb8ffab343220f9458f9dbe8`, based on
`56e23fba`. This lane's commits are `3b53adb8` and `2ccdd5e4`. Required
supporting commits are common carrier identities `9723126a`, bounded codec
workspace `53d95fb0`, typed record fields `44b4c199`, and used-prefix workspace
initialization `c1e54919` (local cherry-picks `d56c9601`, `1e99bfc9`,
`fbf7d576`, `272c131f`). The full-workload baseline remains final
stable **1,132,909,046,630 instructions / 179 rounds**, with current retained
**105,261,812,195 / 49**. No workload settings or behavior change.

`memory/v1.rs` captures only allocation identities and data/error variant tags
before replacing an execution or node. Displaced rows retire exactly the owning
fields whose identities changed. Typed unsafe `snapshot_handle` methods copy
scalars and existing carrier descriptors; the old implicit `Clone` and generic
encode/decode snapshots are removed. Snapshot creation adds no refcounts,
storage accesses or durable metadata. Same-turn temporary task/reply cleanup
and removed-node cleanup retain their exact transfer/retirement rules.
`engine.rs` releases stable row/module guards before retiring displaced owners,
including execution retention cleanup.

`runtime.rs` uses the compiled typed field projection for event counters,
accounting and tracing. `engine.rs` uses it for execution lookup/save/edit,
queue-only publication, wake cancellation and selected scalar reads. Multi-field
selection/accounting keeps one full guard. Empty ready-output flushes return
before opening storage. Root/module ownership, whole-module borrow exclusion,
stable byte authority and IC rollback remain unchanged. No cache or second
ownership graph is added; this lane does not change persisted record layouts.

## Cost model

The old node save constructs one complete-row encode/decode snapshot and, when
both rows have tasks, twelve additional encoded field buffers for six identity
comparisons. The old execution save constructs its row snapshot and eight
encoded field buffers. Row loads create another encoded snapshot. The candidate
uses stack-only typed identity records and direct descriptor copies for these
operations, with no identity serialization or stable calls. Actual collection
encoding/publication and changed-edge retirement remain necessary.

With current compiled codecs, `RuntimeState` is 92 bytes and workflow `State`
is 245 bytes. An event increment requests/publishes its 8-byte field; logical
and physical decrements use 4 bytes, runtime stats read 12, and an execution-map
descriptor uses 24. These are logical field lengths: Arena's fused read can
still copy a preceding prefix, and separate admission/finish field updates add
provider calls compared with one complete-row update. Smaller spans and fewer
temporary encodes do not by themselves prove a whole-workload saving.

## Native evidence

All commands export `CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round12/ownership-native`
and this lane's output `TMPDIR` before sourcing `ver1/tools/env.sh`; checksum
freshness and content fingerprints are enabled. Complete RRts workspace:
**169 tests + 5 doctests passed**. Standalone state contract: **18 passed**.
The two intended query-write/guard-escape compile failures pass. The first
standalone attempt exposed its old `Node.clone`/`Execution.clone` uses and a
missing test-provider dev-dependency; the fixture now uses explicit typed aliases
and declares the already-resolved local platform dependency.

Four new counted-storage tests cover exact node/execution descriptor equality,
zero storage work for typed snapshots/identities and unchanged-edge transfer,
changed optional/nested owners, tagged shared payloads, and new tasks/replies
created and consumed before publication. Every test ends with all counted
allocations freed exactly once. Existing callback/drop loan tests still pass.
Independent IC review found no source-level ownership or ordering blocker.
After the shared used-prefix initialization correction, all 12 focused Takt
checks pass again; the parent lane separately qualifies the four codec cases.

Logs and native receipt are under `rrt/tmp/stable-round3/identity/`:
`native-final-receipt.json`, `native-workspace-final.log`,
`native-state-contract-qualified.log`, and `compile-fail-*.log`.

## Complete matched Heavy16 result

Frozen build source `89f0b324ae9fc260917f2e5dd8f361be54906252`; artifact
`3329c4b981586c1a2cf2e30431d68fff77d9f7783765c2695acc337b17240fd6`.
The canonical uninstrumented build passes public Wire equality and all 587 input
source guards. The source-after guard and independent auditor pass all 52,726
trace rows, seven byte-identical workflow graphs and 1,024 canonical blocks.

| Complete workload | Instructions | Rounds |
| --- | ---: | ---: |
| Final stable control | 1,132,909,046,630 | 179 |
| Ownership + selected fields + corrected workspace | 988,557,099,288 | 162 |
| Current retained control | 105,261,812,195 | 49 |

The candidate uses **12.7417% fewer instructions** and **9.4972% fewer rounds**
than final stable. It remains **9.3914 times** retained instructions. This is a
combined candidate measurement, not an isolated attribution to identities,
field access or the shared codec helper.

All 19,200 workflows, 594,000 visits, 202,800 attempts, 180,000 endpoint
messages, 360,000 accepted frames and 27,600 blocks complete. There are zero
traps, rejected admissions or reoffered frames. Peer calls are 4,853.
Admission-to-completion p50/p95/max are 79.2/89.4/93.0 seconds, versus final
stable 78.6/99.6/103.2. Fleet grown Wasm capacity remains 269,484,032 bytes;
stable capacity is 329,121,792 bytes, up 4 MiB (1.2908%). These capacities are
not live payload or RSS. Complete executed heap tracking charges are
44,814,320,000 instructions, already included in the total; they do not isolate
stable source/copy costs. Wall execution overlapped other builds and is not a
performance comparison.

Raw outputs remain below `rrt/tmp/stable-round3/identity/`: `build/manifest.json`,
`build.log`, `heavy16/heavy16-audit.json`, `heavy16/process-receipt.json` and
`heavy16/memory-trace/`. Build and workload inputs stayed fixed throughout the
run. Select this candidate for integration on complete instruction cost, while
retaining the capacity and median-latency tradeoffs. Actual IC rollback/KEEP
still needs integration qualification; the workload/native gates do not
establish those lifecycle results.
