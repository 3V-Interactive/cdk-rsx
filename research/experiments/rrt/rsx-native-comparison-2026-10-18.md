# Native retained RRT: initial matched results

Performance acceptance requires the same Motoko behavior and unchanged workload,
timing, budgets, admission/callback limits and completion semantics. A candidate
that needs different deadlines, limits or caps to improve its result is rejected
as a performance win. Known behavior gaps stay explicit even when exact workload
counts pass. Later integrated candidates and their instruction/batching checks
are recorded in [round-one comparisons](perf-round1-ic.md).

These are the specialized native retained collections requested after the earlier
encoded-placement experiment. The current Chat uses native collections in RRT
and application state; its canonical Wasm is 3,954,097 bytes, SHA-256
`93614f0da936a4e26b4404cba811a1bc0a45a77c209bcd8bc0dc5869ec9f09d6`.
The [source guard](native-retained-results-2026-10-18/chat-source-build-receipt.json)
checks unchanged source during the build against compressed source snapshot
`907cf6b31567b999e4fc73f2fe0196dcc3f8105489f6ffbf21bc76b15228441f`.

Generic native values/ownership and the native Reactor lifecycle have passed
actual PocketIC 16 qualification, including callback traps, KEEP and nested ABI
rejection. Chat's [original fifteen-check source suite](native-retained-results-2026-10-18/chat-correctness.json.gz)
also passes: authorization, duplicates/conflicts, retention boundaries, evicted
nonce replay and empty Rechain history are checked through real endpoints. Its
four deliberately failed workflows are expected negative cases; all queues and
physical calls drain. The separate benchmark below has no failed workflows.

## Native Fourcans: first qualified heavy result

The native Fourcans Wasm is 5,915,412 bytes, SHA-256
`a8bf76d79aa0394b04b51fce9d721e3caf5eb89f7ddfd57a968b83d7e8f5768b`.
Its unchanged-source guard covers 289 inputs. A benchmark-crate-only
`allow(long_running_const_eval)` lets the pinned compiler finish finite generic
contract hashing; it changes no runtime behavior and removes no contract or
bounds checks. The original source guard and this workaround are preserved in
[the build receipt](native-retained-results-2026-10-18/fourcans-original-source-receipt.json).
This is the baseline before the prepared-call scheduling correction.

The original heavy-mix correctness case passes with 1,800 endpoint deliveries,
5,940 graph visits and 276 blocks. The matched small benchmark separately
completes 60 roots plus four children, 600 deliveries, 1,980 visits and 92 blocks.
All blocks' canonical bytes/hash chains and final certified tips are verified;
all work drains without traps or rejected admissions.

| Heavy smoke metric | Fresh Motoko | Earlier RSX encoded stable | Earlier RSX encoded retained | Native retained |
| --- | ---: | ---: | ---: | ---: |
| Complete drain rounds | 13 | 13 | 13 | 13 |
| Physical Reactor batches | 72 | 80 | 80 | 80 |
| Observed cycles | 6,609,791,606 | 14,416,462,302 | 14,492,510,904 | 12,260,993,538 |
| Completion latency p50 / p95 | 2.4 / 7.2 s | 3.0 / 7.2 s | 3.0 / 7.2 s | 3.0 / 7.2 s |

Native uses 14.95% fewer cycles than the earlier stable RSX implementation and
15.40% fewer than encoded retained, but 85.50% more than Motoko. Fixed waits
constrain this small run's identical drain-round count, so it is not a capacity
measurement. The completed larger workloads follow below.
Intervening port corrections prevent attributing all differences to storage.
There is no full Rust callback/timer instruction total in this result.

Settings are identical: 600ms rounds, 64 frames/1.9MB per batch, a 1B scheduler
instruction budget, 512 logical calls and 40 callback units. Native's total
logical Wasm memory after drain is 4,313,055,232 bytes, including four 1GiB
runtime address reservations; stable memory is 262,144 bytes. Neither logical
allocation nor reservation subtraction is live payload size.

Evidence: [native smoke](native-retained-results-2026-10-18/fourcans-small.json.gz),
[original heavy correctness](native-retained-results-2026-10-18/fourcans-heavy-correctness.log.gz),
[receipt](native-retained-results-2026-10-18/fourcans-small-receipt.json),
[matched historical controls](rsx-placement-comparison-2026-10-18.md#four-cell-heavy-smoke).
The unchanged full source suite completed **7/14 passing**. Six failures concern
missing rich visit-history/per-node inspection fields; the seventh is the original
1M soft-budget case that also fails its Motoko control on PocketIC 16. The
separate 5M qualification passes the same business assertions in 21 rounds with
actual instruction-budget yields. The offline-child/parent KEEP case completes
its business recovery before failing its trace-history assertion. Thus throughput
correctness passes, while full source API parity remains unfinished. See the
[exact assertions and log receipt](native-retained-results-2026-10-18/fourcans-source-correctness-receipt.json)
and [separate 5M run](native-retained-results-2026-10-18/fourcans-reduced-budget-5m.json.gz).

## Native Fourcans: eight and sixteen canisters

Both larger runs complete all 18,000 root workflows plus 1,200 children,
594,000 graph visits, 180,000 logical endpoint deliveries and 27,600 blocks.
Admissions, business counters, sampled canonical block bytes/hash chains and
certified tips pass; no traps, rejected admissions, call/workflow failures or
pending work remain. The rate divides all 180,000 deliveries by the full arrival
plus drain interval, not just the initial 18-second arrival window.

| Canisters | Implementation | Full drain | Deliveries/s | Observed cycles | Physical batches |
| --- | --- | ---: | ---: | ---: | ---: |
| 8 | Fresh Motoko | 54 rounds / 32.4 s | 5,555.56 | 590,236,335,972 | 1,317 |
| 8 | Earlier RSX encoded stable | 402 / 241.2 s | 746.27 | 4,283,553,810,217 | 8,994 |
| 8 | Earlier RSX encoded retained | 386 / 231.6 s | 777.20 | 4,321,642,265,760 | 8,800 |
| 8 | RSX native retained | 305 / 183.0 s | 983.61 | 3,626,215,514,289 | 4,972 |
| 16 | Fresh Motoko | 50 / 30.0 s | 6,000.00 | 632,367,520,776 | 2,133 |
| 16 | Earlier RSX encoded stable | 324 / 194.4 s | 925.93 | 4,278,391,851,222 | 9,793 |
| 16 | Earlier RSX encoded retained | 326 / 195.6 s | 920.25 | 4,320,481,342,245 | 10,045 |
| 16 | RSX native retained | 269 / 161.4 s | 1,115.24 | 3,414,881,087,513 | 4,973 |

Native improves throughput by 31.80% / 20.45% and reduces cycles by 15.35% /
20.18% against the earlier eight-/sixteen-cell stable RSX ports. It remains
5.65 / 5.38 times slower than Motoko and consumes 6.14 / 5.40 times its cycles.
These are different port revisions, so the differences do not isolate storage.
The baseline still has the confirmed prepared-call ordering divergence described
below; its correction will be measured as a separate same-workload candidate.

| Canisters | Implementation | Logical Wasm bytes after drain | Stable bytes after drain |
| --- | --- | ---: | ---: |
| 8 | Fresh Motoko | 2,113,994,752 | 75,497,472 |
| 8 | Earlier RSX encoded stable | 8,726,773,760 | 781,713,408 |
| 8 | RSX native retained | 9,532,604,416 | 524,288 |
| 16 | Fresh Motoko | 3,221,225,472 | 150,994,944 |
| 16 | Earlier RSX encoded stable | 17,336,107,008 | 816,840,704 |
| 16 | RSX native retained | 18,195,939,328 | 1,048,576 |

RSX's logical Wasm totals include one 1GiB runtime address reservation per
canister. Neither these totals nor reservation subtraction measure live object
bytes. Memory is observed outside the timed workload. All variants use one
subnet, 600ms rounds, 1,000 offered roots/s for 30 arrival rounds, the source heavy
mix, 1,024 frames / 1.9MB batches, 500M scheduler budget, 4,096 logical concurrency
and 40 callback units. PocketIC 16 uses ordinary instruction limits and DTS.
No full Rust endpoint/timer/callback instruction total is available; cycles are
not instruction counts. Native p50/p95 completion is 79.8/137.4s on sixteen
canisters; this is overloaded queue drain, not sustainable offered-load capacity.

Evidence: [native eight](native-retained-results-2026-10-18/fourcans-8.json.gz),
[native sixteen](native-retained-results-2026-10-18/fourcans-16.json.gz),
[validated receipts](native-retained-results-2026-10-18/fourcans-large-receipt.json),
[matched controls](rsx-placement-comparison-2026-10-18.md).
Each result embeds the exact harness sources and pins the unchanged canonical
artifact, source receipt and runtime binary.

## Prepared-call priority correction: separate matched candidate

The independently checked 289-input source snapshots differ only in Takt
`engine.rs`: eligible prepared calls now precede local-ready work, with the
logical-capacity guard preserved. Candidate Wasm is 5,916,756 bytes, SHA-256
`123d76be86626358da4447d15b8b2afbec0677f915b413857ec4da6bacae594d`.
The complete heavy workload still passes every count/drain/hash/certificate
assertion, without traps, rejected admissions or call/workflow failures.

| Workload | Baseline native | Priority candidate | Change |
| --- | ---: | ---: | ---: |
| Small 600 deliveries: drain rounds | 13 | 15 | +2 rounds |
| Small: cycles | 12,260,993,538 | 12,750,167,532 | +3.99% |
| Eight cells: full-drain deliveries/s | 983.61 | 923.08 | -6.15% |
| Eight cells: rounds / simulated time | 305 / 183.0 s | 325 / 195.0 s | +20 rounds |
| Eight cells: cycles | 3,626,215,514,289 | 3,317,595,866,004 | -8.51% |
| Sixteen cells: full-drain deliveries/s | 1,115.24 | 1,176.47 | +5.49% |
| Sixteen cells: rounds / simulated time | 269 / 161.4 s | 255 / 153.0 s | -14 rounds |
| Sixteen cells: cycles | 3,414,881,087,513 | 3,299,582,608,177 | -3.38% |

The ordering correction reduces large-run cycles, but throughput is mixed.
Prepared calls run earlier; local finalization now waits longer behind those
calls. Eight-/sixteen-cell median completion rises to 180.0/121.8s; p95 is
188.4/145.2s. Physical batches rise to 5,812/6,002. Restoring this source ordering
alone does not solve the broader performance gap. It is kept distinct from
later instruction instrumentation and any future runtime optimization.

Evidence: [small](native-retained-results-2026-10-18/fourcans-priority-small.json.gz),
[eight](native-retained-results-2026-10-18/fourcans-priority-8.json.gz),
[sixteen](native-retained-results-2026-10-18/fourcans-priority-16.json.gz),
[results receipt](native-retained-results-2026-10-18/fourcans-priority-results-receipt.json),
[exact source delta](native-retained-results-2026-10-18/fourcans-priority-source-delta.json).

## Four-cell Chat smoke

All variants use two application subnets, two canisters each, 256 populated users,
16 channels and 757 memberships. They receive the same 66 sends over two 333ms
arrival rounds: 62 channel messages, four DMs and four sender copies. Every
message's retained contents are checked, and all workflows, inboxes, outboxes and
physical calls drain. No traps, failures or rejections occurred.

| Metric | Fresh Motoko | Earlier RSX encoded stable | Earlier RSX encoded retained | Current RSX native retained |
| --- | ---: | ---: | ---: | ---: |
| Unique messages committed / workflows completed | 66 / 66 | 66 / 66 | 66 / 66 | 66 / 66 |
| Complete drain rounds | 6 | 7 | 7 | 7 |
| Simulated time including drain | 1.998 s | 2.331 s | 2.331 s | 2.331 s |
| Physical Reactor batches | 20 | 19 | 19 | 19 |
| Observed cycles | 1,986,745,856 | 2,189,063,936 | 2,183,463,424 | 2,216,562,048 |
| Total logical Wasm memory after drain | 30,539,776 B | 4,308,860,928 B | 4,308,860,928 B | 4,308,860,928 B |
| Total stable memory after drain | 1,572,864 B | 5,505,024 B | 262,144 B | 262,144 B |

Native is 11.57% above Motoko's cycle debit, 1.26% above the earlier stable
implementation and 1.52% above encoded retained in this small case. Its drain
shape is unchanged from those earlier RSX implementations. This tiny workload
is constrained by discrete scheduling and cross-canister latency; its two-round
arrival window is explicitly too short to establish sustained throughput.

The earlier RSX controls use their frozen source, before subsequent correctness
and native representation changes. Their numbers provide context, not an isolated
causal estimate for native storage. The larger populated-state result follows
below. No complete Rust endpoint/callback instruction total is available here;
cycle debits are not instruction counts. The logical Wasm memory totals include
RSX's 1GiB runtime address reservation per canister, not 1GiB of live payload.
Management memory observations happen outside the measured load/drain interval.

Evidence: [native result](native-retained-results-2026-10-18/chat-small.json.gz),
[active harness](native-retained-results-2026-10-18/chat-small.harness.json.gz),
[receipt](native-retained-results-2026-10-18/chat-small-receipt.json),
[Motoko control](current-control-smoke-2026-10-18/chat-common-harness.json.gz),
[encoded stable](qualification/chat-rsx-final-small.json.gz),
[encoded retained](qualification/chat-retained-first-small.json.gz).

## Chat with 100,000 users and sixty-four canisters

The same source workload populates 100,000 users, 2,000 channels and 300,182
memberships across eight subnets with eight canisters each. It offers 250 sends/s
per subnet (2,000 total), with 40 warmup and 80 measured rounds of 333ms. All
variants finish 79,920 messages/workflows, including 75,924 channel messages,
3,996 DMs and sender copies, and 9,037 history evictions. No traps, rejects,
failed calls/workflows or pending work remain. Verification checks 233 sampled
retained contents, 24 expected evictions and 159 history windows.

| Metric | Fresh Motoko | Earlier RSX encoded stable | Earlier RSX encoded retained | Current RSX native retained |
| --- | ---: | ---: | ---: | ---: |
| Measured commits/s | 1,999.32 | 1,996.77 | 1,996.70 | 1,996.88 |
| Complete drain rounds | 127 | 129 | 129 | 129 |
| Physical Reactor batches | 110,179 | 114,754 | 114,736 | 114,710 |
| Observed cycles | 5,861,785,483,520 | 6,083,545,048,320 | 6,048,162,756,096 | 5,335,071,981,312 |
| Mean measured admission→commit latency | 754.42 ms | 834.64 ms | 834.97 ms | 839.24 ms |
| p95 histogram upper bound | 2,400 ms | 2,400 ms | 2,400 ms | 2,400 ms |
| Total logical Wasm memory after drain | 12,614,369,280 B | 69,003,640,832 B | 69,701,992,448 B | 69,888,638,976 B |
| Total stable memory after drain | 25,165,824 B | 773,849,088 B | 4,194,304 B | 4,194,304 B |

At this offered-load point, native uses 8.99% fewer cycles than Motoko, 12.30%
fewer than the earlier stable implementation and 11.79% fewer than encoded
retained. It does not improve the discrete drain shape or latency here. All
variants pass the harness's finite-window sustainability check, but the arrival
rate limits the experiment: this is not their maximum capacity. In native,
backlog changes from 2,776 to 2,804 across the 26.64s measured window, within the
source threshold, and then drains completely.

Native has 69,069,701,120 logical Wasm bytes immediately after population and
69,888,638,976 after drain. Both include 68,719,476,736 bytes of runtime address
reservation across 64 canisters. Subtracting that reservation still does not
produce live payload size: allocator capacity, metadata and free space remain.
The actual per-canister `wasm_memory_limit` is recorded as 3,221,225,472 bytes
and `memory_allocation` as zero. Stable memory is one 64KiB root page per canister.
Motoko's heap, stable allocation and runtime accounting differ; the totals are
not a comparison of equivalent live object bytes.

Source workload settings remain 1,024 frames / 1,900,000 bytes per batch,
500M scheduler instruction budget, 4,096 logical concurrency and 130 callback
units, with seed42 and 128-byte messages. Measured cycles cover the same source
load/drain interval; memory queries are outside it. Complete Rust instruction
counts remain unavailable. The native and earlier RSX sources contain intervening
correctness changes, so the cycle reduction cannot be attributed to storage alone.

Evidence: [native result](native-retained-results-2026-10-18/chat-100k-250.json.gz),
[exact harness](native-retained-results-2026-10-18/chat-100k-250.harness.json.gz),
[receipt](native-retained-results-2026-10-18/chat-100k-250-receipt.json),
[Motoko control](matched-large-2026-10-18/motoko-chat-100k-250.json.gz),
[earlier stable](matched-large-2026-10-18/rsx-stable-first-chat-100k-250.json.gz),
[earlier encoded retained](matched-large-2026-10-18/rsx-retained-first-chat-100k-250.json.gz).

## Chat at 3,000 sends/s per subnet

The original higher-load point keeps the same 100,000 users, 64 canisters, mix,
seed, payload and settings, raising only offered load to 24,000 total sends/s.
Motoko's retry fully drained and passed verification. Native reached the unchanged
420-round limit with 154,145 workflows still pending. This is a failed high-load
point, not a completed native throughput comparison.

| Metric | Fresh Motoko control | Native retained |
| --- | ---: | ---: |
| Unique messages committed / completed | 959,040 / 959,040 | 809,898 / 804,895 |
| Measured arrival-window commits/s | 17,317.79 | 527.85 |
| Full feed + drain average commits/s | 15,078.53 | Not drained |
| Rounds / simulated time observed | 191 / 63.603 s, drained | 420 / 139.860 s, capped |
| Extra drain rounds after 120 arrival rounds | 71 | 300, limit reached |
| Physical Reactor batches | 99,764 | 449,543, incomplete work |
| Observed cycles | 21,564,719,576,576 | 102,056,503,362,944, incomplete work |
| Final logical Wasm memory after drain | 21,103,443,968 B | Not observed: no drain |
| Final stable memory after drain | 25,165,824 B | Not observed: no drain |
| Sustainable at 24,000/s offered | No | No |

Motoko's measured-window backlog grows from 213,793 to 418,803, and its measured
p95 latency histogram upper bound is 19.2s. It therefore does not establish a
sustainable 24,000 messages/s. All 911,088 channel messages, 47,952 DMs and sender
copies commit exactly; 390,653 history evictions occur. Verification checks 49
sampled retained message contents, 21 expected evictions and 148 history windows;
187 sampled workflow records have already been pruned by their configured
retention. No rejected/failed workflows, call failures, traps, ingress backlog or
queued work remain after drain. Memory observations run after the measured
interval. Motoko's RTS instruction totals retain their source-specific scope and
are not compared with absent full Rust instruction totals.

Native admitted all 959,040 requests without ingress errors, rejected workflows,
failed workflows, call failures or recorded traps. At the cap, 112,786 transport
items and 579 active calls remained; the measured-window backlog grew from
312,876 to 922,323. Sampled retained messages and history bounds passed the
harness checks, but the remaining requested effects were not completed. Cycles
cover the longer capped interval and less completed work, so do not interpret a
cycle ratio as equal-work efficiency. No post-drain memory observation was made.
The native artifact predates the independently tested prepared-call ordering
correction; this result identifies a bad port/load point, not an inherent limit
of native retained collections. [Native capped result](native-retained-results-2026-10-18/chat-100k-3000.json.gz),
[exact harness](native-retained-results-2026-10-18/chat-100k-3000.harness.json.gz),
[receipt and final counters](native-retained-results-2026-10-18/chat-100k-3000-receipt.json).

The original finite arrival window and 300-round drain cap are unchanged. The
prior Motoko host-ENOSPC failure remains separately archived; this is an explicit
retry, with checkpoints preserving measured data before final observers.
Evidence: [completed control](native-retained-results-2026-10-18/motoko-chat-100k-3000.json.gz),
[exact harness](native-retained-results-2026-10-18/motoko-chat-100k-3000.harness.json.gz),
[receipt](native-retained-results-2026-10-18/motoko-chat-100k-3000-receipt.json).

A query-only inspection during the unfinished native high-load run found
291,979 pending workflows, a scheduler-published backlog of 271,404, and 636 instruction
budget yields over 764 turns. All 64 controllers were armed, while only 914
incoming frames, 244 outgoing frames and 32 physical calls remained. These
observations narrow the investigation toward servicing ready workflow work under
the budget, rather than assuming an unarmed timer or only network saturation.
The published backlog is an estimate from eligible drivers (Takt reports pending
executions), not a count of runnable tickets; the scheduler coalesces roughly
five drivers per canister. These counters do not establish which operation
consumes the instructions. Independent source review did confirm a scheduling
divergence: Motoko tries eligible prepared calls before local ready work, while
this frozen Rust engine returns after local ready work before trying calls.
Continuous admissions can therefore starve launches. The correction will be
benchmarked separately after preserving the unchanged baseline. The inspection
used the existing picjs query codec, no ticks/updates/time changes, and the IC
clock was identical before/after all 64 stats queries. The benchmark itself and
its artifact were unchanged. [Native diagnostic snapshot](native-retained-results-2026-10-18/chat-native-high-live-1.json.gz)
and [Motoko diagnostic snapshot](native-retained-results-2026-10-18/chat-motoko-high-live-1.json.gz)
were taken at different workload stages and are not a direct throughput ratio.
