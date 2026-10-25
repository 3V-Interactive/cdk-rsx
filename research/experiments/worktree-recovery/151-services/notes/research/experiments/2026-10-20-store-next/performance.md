# Stable performance round

Base `6a19090e`. Stable Heavy16 control `3080b0ed…` costs
2,211,971,170,483 complete instructions / 349 rounds; retained control
`d24e6087…` costs 105,190,233,309 / 49. Work, settings, exact retry bytes,
ownership and recovery requirements stay fixed. Retained kernel anchors remain.

## Attribution before changing algorithms

Diagnostic commit `23a87746` adds `stable-profile` to RRts common, selected by
the existing Reactor instruction-profile feature. No dependencies or locks
change. It wraps the real Arena provider with logical Storage and physical
Memory counters, active only inside Controller::run_turn, including Store frame
finalization. Dumps happen after taking the counters and reading Counter0.
At most 16 turns per canister are dumped. Fixed scalar TLS has no allocation or
authoritative durable cache. Unwinding clears the active counters; IC traps
restore their previous state with the message.

The actual IC 60-root/four-child complete graph screen drained in 13 rounds.
All 52 turns were captured. Artifact `90abd1b1832c057efaf52177c790589c350f707c1cf174359b50240e6b4a1460`;
receipt `rrt/tmp/store-round2/performance/profile-control.json`.

| Controller-turn observation | Total |
| --- | ---: |
| Scoped Counter0 instructions | 4,914,894,387 |
| Logical Storage reads / bytes | 184,475 / 225,033,850 |
| Logical Storage writes / bytes | 85,186 / 57,461,275 |
| Raw provider reads / bytes | 330,501 / 242,778,970 |
| Raw provider writes / bytes | 129,835 / 57,960,819 |
| Allocations / frees | 9,061 / 8,733 |
| Growth calls / 64 KiB pages | 25 / 25 |

Raw Arena reads/writes are nonempty on these paths: headers, anchors, combined
reads, guarded payload accesses and positive resize-copy iterations. Thus the
20+n raw read/write API debit is 309,946,509, 6.31% of the observed turn total.
Tracking/growth fees and ordinary Wasm work are separate. Existing phase clock
instrumentation and counter observers affect these diagnostic instructions;
debug formatting/printing is outside the scoped delta. This is not a whole-app
cost decomposition or the uninstrumented selection measurement.

The sparse worktree initially omitted rrts/tests and .cargo configs; these were
materialized. A diagnostic wrapper comparison against the unprofiled public
schema failed because the existing instruction-profile feature adds its own
query; the diagnostic was rebuilt without that inappropriate reference. No
codec fallback or application schema was added. Logs preserve those attempts.

## Candidate: bounded encoded map search and publication

The old map decodes every key/value in each visited node for point access.
Replacing one row also reencodes and writes the whole node. Streaming/range
traversal eagerly decodes node values that may never be yielded. RRts reaches
these paths through execution/node saving, scheduler indexes and transport.

The candidate keeps the existing node byte layout and owning API. Point search
decodes only probed keys and the selected value. Existing-key replacement retires
the redundant incoming key, transfers the old value to the caller and writes
only the new value span. It reuses the encoded root for structural insertion;
the original split child reuse test remains passing. Iterators retain encoded
bytes per tree level and decode values on demand. No authoritative cache or
decoded nodes survive the operation/iterator.

All 11 stable collection tests pass, including randomized split/rotation/merge,
reopen, dynamic borrowed keys, ownership and escaped-guard tests. A new multilevel
test counts exactly one value decode for lookup/replacement, one value-sized
write, and one decode per yielded early-stop/range item. The complete RRts
workspace passes 163 native tests and five doctests. Full-workload qualification
is pending; no candidate performance improvement is claimed yet.

## Candidate: scoped read workspace

`Storage::read_with` synchronously visits initialized bytes after checked
generation/length admission. Its object-safe callback cannot retain the slice;
a compile-fail test establishes that boundary. Existing providers have the
ordinary Vec/read default. Arena lends the same checked bounded combined-read
stack workspace directly, without a per-read output Vec/zero/copy. Large reads
keep the ordinary bounded-provider fallback. Stable64 copy/first-touch fees are
not removed.

Fixed codec reads, Store module records and collection Cell/shared reads use
this path. Point-map lookup decodes from the temporary workspace; replacement
retains encoded root bytes only if the key is absent and structural insertion
needs them. Iterator/builder frame types and helpers remain unchanged. All
compiled fixed codecs construct scalar/handle snapshots without provider
reentry; explicit dynamic key comparison uses the borrowed provider directly.
The profiler forwards scoped reads and still counts the actual provider calls.

All Stable/Store/Collections native tests and their doctests pass, as does the
complete RRts 163-test/five-doctest workspace. New tests cover small/large/empty
visitor reads, nested reads, callback errors, overflow/bounds/stale rejection
before visiting and slice-escape rejection. Actual workload and IC qualification
are pending; no further performance improvement is claimed yet.

All commands use `CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round12/ownership-native`
and `TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/store-round2/tmp/performance`
before sourcing `ver1/tools/env.sh`. Outputs stay in
`rrt/tmp/store-round2/performance/`. Native commands:

```sh
cargo test --manifest-path ver1/Cargo.toml --locked --offline -p cdk-rsx-collections --test stable
cargo test --manifest-path rrts/Cargo.toml --locked --offline --workspace --message-format=short
```
