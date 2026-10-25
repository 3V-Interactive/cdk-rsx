# Pooled private Takt heads: final qualification

2026-10-19. Frozen runtime `87e836c4` passes the selected canonical, native,
application and actual IC lifecycle gates. Relative to phase 4, full Four8 uses
8.60% fewer whole returning-entry instructions; ordinary Four16 finishes in 167
rounds versus 195. Populated Chat improves cost slightly and retains the same
fixed-rate completion rounds. This selects a measured RRT implementation change;
it does not establish Motoko-speed parity or an all-workload capacity ceiling.

## Final source and integration boundary

The implementation replaces only private Node/Execution head Cells with typed
`NativeMap` values. Each execution retains its independently owned node map.
Ordinary domain-value get/put/replace operations hide slot lowering, lifting and
Store capabilities inside Collections. Checked monotonic logical IDs, no public
head Cell aliases, replacement without missing-entry resurrection, exact owning
reference deltas, supported Data/Error fallback and callback lifetimes are
preserved. The [alias audit](experiments/takt-head-slots/native-adapter.md) and
[terminal memory/time screen](experiments/native-head-engine/terminal.md) document
the implementation and its limits. Terminal trimming retires only an already
empty node-map owner; its nonempty guard remains.

The minimal integration is **ten files: six Collections source/tests and four
Takt source/tests**, recorded with exact hashes and a net patch in
[integration.json](qualification/takt-native-heads-final-2026-10-19/integration.json).
Its source commits are `b0cf7ebd`, `e757e488`, `729c20e7`, `fb4c6c9a` and
`87e836c4`. Use that reviewed net change rather than importing all intermediate
research commits. It excludes obsolete experiment implementations, benchmark
wrappers/settings, and whitepaper benchmark appendices. The independent
result-retention fix is already main `a7502038`; preserve it without duplicating
its commit/test. Qualified runtime `87e` includes the same fix. No eviction branch
is exercised in the performance runs: Four has at most 2400 total workflows per
actor, and Chat at most 1249 admitted workflows per actor, below each engine's
max_results = 4096.

Main's later `7df56831` unsafe Memory authority/implementer-marker change is
**not in measured 87e source**. Parent reviewed its compile-time boundary,
documentation and fixtures separately and reported no storage/cache or behavior
change. Preserve that boundary during integration and identify this explicit
source exception; do not label main source byte-identical to 87e. No descriptor
cache candidate or unselected Cell projection experiment is included here.
Kernel/design reconciliation belongs with the accepted integration.

Parent's integration gate also passes the ten primitive/adapter tests and sixty
Takt tests across eight groups on the ten selected files plus main's unsafe
authority boundary. The Takt execution phase takes 0.30 seconds after 98 seconds
of compilation. This is an explicit additional compile/native boundary gate;
the actual IC artifacts below remain the recorded frozen 87e builds.

## Matched application results

All Four runs keep the qualified phase-4 topology, arrivals, instruction budget,
callback/concurrency limits, payload/body limits and batching. Full runs submit
18,000 roots plus 1200 children: **19,200 workflows, 594,000 visits, 202,800 task
attempts, 180,000 endpoint deliveries, 27,600 blocks and 360,000 wire frames**.
Every count matches; all transport, scheduler, callback and physical-call tails
close. Traps, rejections and failed work are zero. Ordinary16 uses the same total
arrival population spread over sixteen canisters, rather than doubling work.

| Final artifact workload | Phase 4 | NativeMap trim | Change |
|---|---:|---:|---:|
| Four8 whole returning-entry instructions | 1,196,059,712,206 | 1,093,159,110,917 | -8.6033% |
| Four8 ordinary charged cycles | 2,627,581,502,115 | 2,416,194,042,580 | -8.0449% |
| Four8 ordinary rounds, feed + drain | 217 | 212 | -2.3041% |
| Four16 ordinary charged cycles | 2,596,757,977,847 | 2,403,033,040,774 | -7.4603% |
| Four16 ordinary rounds, feed + drain | 195 | 167 | -14.3590% |
| Chat100k whole returning-entry instructions | 1,614,564,245,103 | 1,602,790,089,653 | -0.7292% |
| Chat100k ordinary charged cycles | 5,052,637,411,712 | 5,028,722,909,568 | -0.4733% |
| Chat100k rounds, feed + drain | 129 | 129 | unchanged |

Four8 ordinary p50/p95/maximum latency falls from 111.6/124.2/127.2 seconds to
111.0/121.8/124.2. Four16 falls from 97.2/110.4/115.2 to 78.6/93.6/97.2 seconds.
Whole-entry observations include all successful receive, ingress, timer,
self-call and SDK callback work, including Store finalization and deferred polls.
They add a small matched observer cost and exclude uncommitted trapped entries;
these performance runs have no traps. Four8 callbacks close exactly:
5907 SDK callbacks = 4264 receives + 1643 continuations; 149 timer executors have
149 scope callbacks. There is no Four16 instruction observation in this packet.
Cycle debits, simulated time and host wall time are separate measurements.

Derived processing rates use the entire feed-plus-drain interval: 130.2→127.2
simulated seconds for eight canisters, and 117.0→100.2 seconds for sixteen.
They describe this fixed matched workload, not an independently measured maximum
sustainable offer rate. Logical messages are processed endpoint items, distinct
from batched IC calls and wire result/event frames.

| Per simulated second | Phase 4, 8 | NativeMap, 8 | Phase 4, 16 | NativeMap, 16 |
|---|---:|---:|---:|---:|
| Endpoint logical messages | 1,382.49 | 1,415.09 | 1,538.46 | 1,796.41 |
| Permanent Rechain blocks | 211.98 | 216.98 | 235.90 | 275.45 |
| Graph visits | 4,562.21 | 4,669.81 | 5,076.92 | 5,928.14 |
| Completed workflows, including children | 147.47 | 150.94 | 164.10 | 191.62 |
| Physical batch calls | 35.41 | 33.52 | 38.16 | 43.77 |

The eight-canister observer also records complete-entry costs. Each mean divides
all instructions for that entry by all its successful invocations. Larger batch
packing can increase receive cost per call while reducing total calls. A turn
includes useful workflow/reducer/storage work under the unchanged 500-million
instruction soft budget, plus work through wrapper return; its cost is not
scheduler overhead alone.

| Complete returning entry | Calls | Mean instructions |
|---|---:|---:|
| reactor_receive | 4,264 | 21,913,231.32 |
| reactor_turn | 1,643 | 502,664,997.25 |
| start | 18,000 | 5,490,158.75 |
| canister_global_timer | 533 | 744,748.47 |
| timer_executor | 149 | 27,655,269.11 |
| cdk_reply_or_reject | 5,907 | 11,914,691.13 |
| timer_scope_reply_or_reject | 149 | 818,645.22 |

Chat uses 100,000 users, 2000 channels, 300,182 memberships, 64 canisters over
eight subnets, the unchanged seed/128-byte body, and 250 offered messages/s/subnet
over 40 warmup + 80 measured 333 ms rounds. Both representations finish all
79,920 workflows/unique commits, 323,676 visits and 83,916 attempts; the final mix
is 75,924 channel messages, 3996 DMs, 3996 sender copies and 9037 retention
evictions. The observer also matches 78,676 requests, 78,676 results and 157,352
accepted frames, with no duplicate frames. All 64 canister tails close and the
same finite-window sustainability criteria pass. Chat callbacks close exactly:
111,496 SDK callbacks = 111,496 peer receives, with no continuations; 4013 timer
executors have 4013 scope callbacks. Measured p50/p95 histogram bounds remain
1200/2400 ms. This load demonstrates a small cost reduction, not higher capacity.

The ordinary Chat management snapshot reports identical logical Wasm allocation
after population and 204,472,320 fewer allocated bytes across 64 canisters after
drain. These outside-measurement figures include reserved/high-water memory;
they are not live retained bytes, RSS or proof of a memory ceiling improvement.
Small Chat correctness passes **15 checks**, including authorization, duplicate
identity/body rejection, local/same-subnet/XNet delivery and retained history.

The first Chat observer attempt accidentally used the ordinary harness. It was
stopped, explicitly marked invalid and excluded from every comparison. The final
observer uses the exact phase-4 diagnostic harness with all fourteen source pins
unchanged. The ordinary run was not restarted. Its raw output and wrapper
receipts use separately recorded directories; the packet preserves both. The
discarded attempt, negative exit status and corrected launch are retained.

## Canonical builds and actual lifecycle

Both apps generate **fresh native root::candid()**, match the phase-4 DID bytes,
and pass normal prepare/inspect/check-candid/publication with six-file canonical
markers. Four's final prepared Wasm is byte-identical to the earlier provisional
screen, so its exact earlier ordinary/observer runs execute final canonical
runtime bytes. Fresh Candid equality closes that earlier interface limitation.

| Canonical build | Complete pipeline | Native stage | Raw Wasm stage | Source guard |
|---|---:|---:|---:|---:|
| Four | 269.075 s | 268.434 s | 0.492 s, content-fresh | 342 unchanged inputs |
| Chat | 103.162 s | 69.770 s | 102.573 s | 295 unchanged inputs |

These use the exact reviewed `552ea` parallel-stage helper, copied as tool-only
`ccfa6430`, distinct exclusive targets, the pinned compiler and sixteen jobs per
Cargo stage. Both checksum freshness and content fingerprinting are enabled.
Stages reaped their workers before releasing targets; selected Cargo provenance
and content fingerprints are archived. The Chat stages actually overlap, but
this is not a matched sequential-build benchmark. The final ordinary hashes are
Four `e667a344428b3f468fdf0e4e2e814365b91d4662a597524e555bed6872cac45e` and
Chat `27e8545400dc1b2002fcae84fb742ba864282556f07a2665f9ebc4170ba4de1d`.

Four fresh Takt canonical fixtures (original, revised typed root, incompatible
contract and changed definition) all pass their markers, with **502 source inputs
unchanged**. They take 249.718/175.358/99.350/103.638 seconds, 628.081 seconds
total; the first fixture's target was cold for Wasm standard-library/dependency
artifacts. The source-identical PocketIC-only host runner is reused with its
source, manifest, relevant lock closure and executable hash checked explicitly.

The actual IC engine gate passes **16 assertions in 9.167 seconds**: typed-root
KEEP and u64-to-u128 data conversion; namespace/history/absolute-wait preservation;
incompatible saved-contract rejection with old-program rollback; changed-definition
blocking/restoration; unresolved response-address pins; timeout/address/late-reply
preservation across KEEP; early logical reply retaining physical ownership;
sibling survival after callback trap; and Unknown for a handler returning no
reply. Its intentional trap/rejection cases are separate from trap-free
performance observations. Independent read-only audits verify frozen source,
canonical equality, callback closure, all final counts and this lifecycle gate.

Separate [primitive lifecycle qualification](native-map-lifecycle-ic-2026-10-19.md)
covers 2 MB owning aliases/ValueSlot fallback, late trap, changed-binary KEEP,
bad-contract rejection and bounded cleanup. Separate
[SDK regression evidence](native-map-sdk-regression-2026-10-19.md) covers 96 rows
and 2568 calls: behavior and memory match; stable/heap/upstream instructions are
exact; retained rows have tiny deterministic +6/+10 instructions/call, at most
0.0012854%, kept explicit and accepted by parent as immaterial. That primitive
evidence does not replace the retargeted Takt engine gate.

The native singleton scalar regression and terminal memory/time tradeoff remain
visible in the linked research. The engine-wide global node map remains rejected
as an immediate change: it would lose the independent owning detach unit and
require a separately designed bounded-cleanup mechanism. No such workaround or
asynchronous queue is included.

The [final receipt](qualification/takt-native-heads-final-2026-10-19/receipt.json)
archives final source snapshots/guards, source/test-only integration patch,
canonical artifacts and stage provenance, raw controls/candidates, exact audits,
independent reviews and the invalid attempt. Earlier short/full8 ordinary source
and Wasms remain in the [initial packet](qualification/takt-native-heads-ic-2026-10-19/receipt.json).
The separate [research-history import](qualification/takt-native-heads-final-2026-10-19/research-history.json)
and tar preserve both experiment directories, the indirect-map/native-adapter/
Takt-adoption reports and all archived intermediate/native evidence. They contain
no runtime or whitepaper files. The runnable Observed research wrapper retains
main's unsafe Memory marker and safety comment; immutable historical snapshots
remain as executed. No extra build or timing run was performed for this archival
adjustment.
All nominated gates are complete; accepted main integration and any independent
descriptor-cache combination remain separate work.
