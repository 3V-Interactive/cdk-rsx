# Stable performance round

This report records the performance lane's sequential experiments. The subsequent
[combined qualification](integrated.md) rechecks all integrated authoring,
ownership and upgrade changes: retained 105,261,812,195 instructions / 49 rounds;
stable 1,132,909,046,630 / 179. The stable instruction improvement from the first
baseline remains 48.78%; the original artifact-specific measurements below are
preserved with their sources.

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
workspace passes 163 native tests and five doctests. The complete Collections
package also passes its ten retained tests, eleven stable tests and two doctests;
the retained collection implementation itself is unchanged.

## Map result and qualification

Canonical uninstrumented artifact `47b46dcdb6a0f575c480613252c229eae73e19cea0323b037b5103e0119c204c`
was built from `4fdb6f0a`, with all source inputs unchanged and the same public
Wire schema. The fixed complete Heavy16 run and auditor pass. Complete metered
instructions are **1,345,459,982,436 / 223 rounds**, versus
2,211,971,170,483 / 349: **39.17% fewer instructions and 36.10% fewer rounds**.
It remains 12.79 times the retained control's instructions.

All 19,200 workflows, 594,000 visits, 202,800 attempts, 180,000 endpoint
deliveries, 360,000 accepted frames and 27,600 blocks complete. There are no
traps, rejected admissions or reoffers; 1,024 canonical blocks are independently
verified. Peer calls drop from 10,518 to 6,635 under the unchanged settings.
The source-after guard and all trace checks pass. Wall time overlapped a
diagnostic compile and is not used for a performance comparison.

The equally instrumented 64-workflow screen still captures 52 turns and drains
in 13 rounds. Turn instructions fall from 4,914,894,387 to 3,042,990,659.
Logical read bytes increase slightly, from 225,033,850 to 227,886,886, due to
search before new-key structural insertion. Logical write bytes fall from
57,461,275 to 35,297,211. Allocation/free/growth counts are unchanged. This
supports a codec/copy reduction rather than attributing the improvement to fewer
raw API calls. The diagnostic artifact is `44061338…`; its receipt is
`map-profile.json`.

All five Fourcans public lifecycle gates pass on the uninstrumented artifact:
heavy graphs, complete state plus 80 sampled block-byte preservation through
drained KEEP, fresh work afterward, pending KEEP rejection without identity/state
refresh, and completion of the original wait followed by successful KEEP.
First/second/wait-tail rounds are 13/13/101.

A fresh stable-probe V1 built against this exact Map also passes the existing
runner's first six gates: split/pop/replacement/movement/removal sharing;
clear/reuse and read-only byte equality; forgotten Cell and Map edit whole-image
rollback with fresh use; explicit update rollback after stable retirement and
native child removal; and exact-artifact KEEP without stable writes. These are
same-artifact gates; unchanged node layout does not imply compatibility with the
old control's compiled policy. No old-artifact upgrade is claimed.

Compact receipts are `map-heavy16/heavy16-audit.json`, `map-lifecycle/result.json`,
`map-stable-rollback/result.json` and `map-profile.json` below the output root.
The mutation runner is a generated prefix of the existing stable-lifecycle
script, stored outside the source tree. IC review found no new bounds/ownership
blocker. Scoped `Storage::read_with` is the next separately measured candidate.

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
before visiting and slice-escape rejection. This primitive adds no cache,
prefetch or placement policy. Collections choose the exact record/node read
length; the provider lends its existing checked workspace only during the
synchronous call. No borrowed workspace survives that call or enters a cache.

## Selected result: map plus scoped read workspace

Canonical uninstrumented artifact
`2972dea30287efcef51a21c31d1b1e6a800b59fef42a92966b20c918cfa4ced7`
is built from `0ad3bf60c467b3f70ac276a141f899d6b6e0b5cc`. Public Wire equality,
all 564 build inputs, seven unchanged workflow graphs and the source-after guard
pass. The complete matched Heavy16 audit verifies all 55,516 trace rows and the
same business work reported above, with zero traps, rejected admissions or
reoffered frames.

| Uninstrumented complete workload | Instructions | Rounds |
| --- | ---: | ---: |
| Retained control `d24e6087…` | 105,190,233,309 | 49 |
| Original stable control `3080b0ed…` | 2,211,971,170,483 | 349 |
| Encoded map `47b46dcd…` | 1,345,459,982,436 | 223 |
| Map plus read workspace `2972dea3…` | 1,132,656,131,451 | 188 |

The selected candidate uses **48.79% fewer instructions and 46.13% fewer rounds**
than the original stable control, and **15.82% fewer instructions** than Map
alone. It still uses **10.77 times** the retained control's instructions. Peer
calls are 5,688. Logical grown stable capacity after drain is 324,665,344 bytes
across 16 canisters, versus 325,124,096 for Map alone; logical Wasm capacity is
269,484,032 bytes. These capacities are not live payload or resident memory.
The process overlapped other builds; host wall time is not a comparison metric.

The equally instrumented screen remains 64 workflows, 52 captured turns and 13
rounds. Artifact
`1c59d8a9b90602c355d8e690354cd9b09c995c2a6f115a130577eb9080c1bb00`
reduces scoped instructions from 3,042,990,659 to 2,590,803,255, or **14.86%**.
Every other logical/provider counter is exactly equal to Map alone:

| Controller-turn observation | Map and read workspace |
| --- | ---: |
| Logical Storage reads / bytes | 185,548 / 227,886,886 |
| Logical Storage writes / bytes | 85,186 / 35,297,211 |
| Raw provider reads / bytes | 331,574 / 245,649,174 |
| Raw provider writes / bytes | 129,835 / 35,796,755 |
| Allocations / allocated bytes / frees | 9,061 / 2,041,642 / 8,733 |
| Resize / length calls | 0 / 14,164 |
| Growth calls / 64 KiB pages | 25 / 25 |

The unchanged provider traffic excludes lower API volume as the cause of this
additional improvement. The remaining reduction includes transient
decode/allocation/zero/copy work and any changed heap first-touch fees from the
different workspace lifetimes and addresses; the scoped screen does not separate
those terms. These allocation counters describe stable allocations, not the
removed transient Vec allocations. Raw read/write
20+n debit is 290,674,109 for both candidates; native page tracking and growth
remain separate, and diagnostic instructions remain observer-affected. The
uninstrumented complete workload selects the candidate.

All five Fourcans application lifecycle gates pass again on this exact selected
artifact, including drained KEEP, fresh work afterward, pending KEEP rejection
with no identity/state refresh, and completion of the original wait followed by
successful KEEP. First/second/wait-tail rounds remain 13/13/101. A fresh
stable-probe V1 built against this exact SDK also passes the same six ownership,
clear/reuse, read-only image, forgotten guard, update rollback and exact-artifact
KEEP gates described above. Neither gate claims an upgrade from an old compiled
policy or a historical migration chain.

Compact receipts below the output root are
`readwith-heavy16/heavy16-audit.json`, `readwith-lifecycle/result.json`,
`readwith-stable-rollback/result.json` and `readwith-profile.json`. Native logs
are `readwith-native-final.log` and `readwith-workspace-final.log`. The two
earlier controls, candidates and reports remain in place; no duplicate full
qualification pack was made. IC review found no new bounds, provider-lifetime
or ownership blocker. Remaining stable costs include codec/publication and
ordinary Wasm work; this result does not claim stable/retained parity.

All commands use `CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round12/ownership-native`
and `TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/store-round2/tmp/performance`
before sourcing `ver1/tools/env.sh`. Outputs stay in
`rrt/tmp/store-round2/performance/`. Native commands:

```sh
cargo test --manifest-path ver1/Cargo.toml --locked --offline -p cdk-rsx-collections --test stable
cargo test --manifest-path ver1/Cargo.toml --locked --offline -p cdk-rsx-stable -p cdk-rsx-store -p cdk-rsx-collections
cargo test --manifest-path rrts/Cargo.toml --locked --offline --workspace --message-format=short
```
