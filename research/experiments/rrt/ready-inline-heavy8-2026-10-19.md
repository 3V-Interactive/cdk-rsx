# Inline ready FIFO: matched heavy-eight qualification

Select the HRRT portion: complete-entry instructions fall 1.7903%, ordinary
cycles fall 1.2116%, and every final block tip is certified. Its four source/test
paths were imported byte-for-byte into main as `e32d5e29`. RRT's FIFO remains
experimental: its tiny observed cost reduction is provisional because the
candidate leaves deferred certificate publication at the measurement boundary
while its control publishes every final tip.

A later matched **sixteen-canister** rerun now resolves that publication limit
using host `6a270569` and the same immutable `bb261ec5` artifacts. Do not select
the RRT FIFO: its small instruction saving is accompanied by worse throughput
and latency on the current target workload. The HRRT selection above is unchanged.

| Sixteen-canister result, including measured publication tail | Cached-Wake control | Inline FIFO |
| --- | ---: | ---: |
| Complete-entry instructions | 534,809,567,869 | 533,266,750,832 |
| Rounds (primary + tail) | 85 + 1 | 88 + 1 |
| Primary deliveries / simulated second | 3,529.41 | 3,409.09 |
| Completion latency p50 / p95 / maximum | 32.4 / 44.4 / 47.4 s | 33.0 / 45.6 / 49.2 s |

Both FIFO arms finish identical work without traps in the same total rounds and
publish all final tips after one ordinary tail round. Independent review found
small placement differences in 46 primary rounds and one primary published
prefix of 1,416 versus 1,417; both finish at 1,724. Do not claim unchanged observer
placement for this pair. The primary observer count
is 533,260,613,462; the tail adds 6,137,370. Instructions including the tail fall
0.2885%, but three additional rounds and worse latency do not meet the current
performance goal. No new code or benchmark limit was introduced. Root reaped
both processes successfully; all guarded source/host inputs remain unchanged.
Raw results and receipts are under ignored
`rrt/tmp/perf-round8/rrt-ready-inline-tail-full-{ordinary,observer}-16/`, produced
by `rrt/tmp/perf-round8/run-fifo16-tail.py`. Earlier eight-canister results below
retain their original scope.
Independent accounting and perturbation evidence:
`rrt/tmp/perf-round8/rrt-fifo16-independent-review.json`.

| Variant | Reused control instructions | Candidate instructions | Change | Ordinary cycle change | Rounds | Physical batches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| RRT, provisional | 544,071,287,525 | 542,906,089,990 | −0.21416% | −0.18475% | 108 → 107 | 2,593 → 2,599 |
| HRRT, selected | 194,932,653,844 | 191,442,736,358 | −1.79032% | −1.21162% | 62 → 60 | 1,268 → 1,283 |

Ordinary RRT admission-to-completion p50/p95/maximum remain 49.2/57.0/58.8 seconds.
HRRT improves from 10.2/21.0/27.6 to 9.0/19.2/27.0 seconds. These are simulated
IC times. Overlapped processes do not establish a host-wall speed comparison.

The implementation is `0f11d9d1`, independently based on `c48eba43`. Actual fresh
builds use `bb261ec5ff5cd02a9e7314512a67fb65b8298523`, which adds the already
selected RRT-only wake change `d6157f95`; HRRT's wake implementation is unchanged.
Controls are the qualified cached-Wake RRT `0c34661c` artifact and HRRT Wire
`230e996d` artifact, reused by hash without rebuilding. RRT uses default features;
HRRT uses the same `codec-locality` feature as its control. The older control
source closures differ from the current base; the pins retain the complete path
differences, including non-selected test/docs/tool inputs. No new SDK or Store
change was introduced for this experiment.

The private scratch FIFO holds zero or one Work inline, spilling to an ordinary
VecDeque on the second simultaneous item. Spill preserves order and keeps deque
capacity for the rest of the invocation. Queue flags, trace/save/flush/change
ordering, persistent/global queues, scheduler policy, graph JSON, wire bytes and
physical callback ownership stay unchanged. Empty VecDeque construction already
avoided allocation; this removes the first temporary push allocation on
singleton paths. A growing destination queue can still allocate. Native scratch
size is 40 bytes versus 32 for VecDeque, with a 24-byte Work; this does not measure
an emitted Wasm frame, allocation count or IC tracking-region touches.

The native gate at `0f11d9d1` passes 96 tests: HRRT 4 library + 34 engine; RRT
10 library + 47 engine + 1 large parallel-result test. New checks cover spill/FIFO
ordering, singleton reuse, reentrant admission, and replacing a queued negative
reply with positive evidence without duplicate ready work or changed trace and
physical-handler accounting. The selected RRT wake had its separate prior gate;
fresh native interfaces, Wasm and actual IC runs use the combined `bb261ec5`.
Full locked offline metadata resolved all three workspaces and the standalone
heap Wasm tool before freezing. Fresh interfaces match their controls exactly.
All 565 RRT and 274 HRRT guarded inputs match committed source; the unchanged-body
observers preserve 4,455 and 2,617 original bodies respectively and all four
callback slots. RRT canonical compilation took 163.58 seconds plus a 3.06-second
typed verifier link; HRRT's fresh native/interface/Wasm/plain packing took 51.35
seconds. Pinned compiler and content/checksum freshness were used throughout.

Only the unchanged heavy-eight gate was run: one application subnet, 1,000 root
ingresses/second for 30 arrival rounds of 600 ms, a 500M instruction budget,
concurrency 4,096, batches 1,024 / 1.9 MB and 40 callback units. Each lane has
fresh independent ordinary and complete-entry-observer instances. Every run
commits 18,000 roots and 1,200 child workflows, 594,000 steps, 202,800 task
attempts, 180,000 endpoint deliveries, 27,600 business blocks and 360,000 wire
items. All 512 sampled canonical blocks pass the typed Wire/hash checks; retry
bytes match. No workflow/transport errors, traps, rejected admissions, physical
callback tails or immediate scheduler tails remain. Each observer's 120
before/after counter deltas and callback counts balance, and its placement and
per-canister rows exactly match the corresponding ordinary run. Independent
source/artifact/work/accounting reviews pass for both lanes within that scope.

RRT's ordinary and observer certified prefixes are both
`[3449,3449,3449,3449,2937,3449,3424,3449]`; both control prefixes are all `3449`.
Every durable final tip is `3449`. HRRT candidate and control publish all final
tips. Rechain hashes each block synchronously at commit; its Publisher separately
coalesces certified-root publication on a fixed one-second deadline. The existing
heavy harness verifies the returned published prefix without ticking to flush
that deferred tail. Thus RRT's small delta is not an equal completed-publication
cost comparison. Those 537 later blocks are already hashed and committed. No additional run
or timer flush was performed to change this boundary.

[Compact pins](qualification/ready-inline-heavy8-2026-10-19/pins.json) identify the
actual artifacts, controls, escaped raw Wasm, commands, raw results, source guards,
native logs and independent reviews. They also preserve the initial RRT
preflight failure: the canonical builder selected the new tree's absent ignored
`.rustup` cache and stopped before compilation. Physical cache links fixed the
environment; the successful retry used a separate `canonical2` directory. The
failed directory and original preliminary comparison remain untouched; the v2
comparison makes the certification limit explicit. All four IC processes were
reaped and all three owned build-target leases released. No further benchmark
runs are planned for this lane.

The selected paths under `hrrt/crates/hrrt-takt/` are `src/engine.rs`,
`src/lib.rs`, `src/ready.rs` and `tests/engine.rs`, including the queue's unit tests.
HRRT remains heap-only and loses state on upgrade. This gate neither changes
that limitation nor qualifies additional lifecycle behavior. Whole-entry totals
include allocation, drops, executor/application work and IC tracking, plus small
observer overhead; they do not isolate the price of a temporary queue allocation
or establish mainnet throughput or statistical significance.
