# HRRT ordinary-heap experiment: first IC results

The heap-only implementation completes the matched full eight-canister workload
using **48.66% fewer instructions** than selected persistent RRT. It finishes in
75 rounds instead of 149. This measures the complete heap port, which changes
layout, allocation, ownership and adapters together; it is not an isolated timing
of retain/release. It does not replace persistence or establish that the remaining
cost is an unavoidable Rust overhead.

The subsequent [matched Chat run](hrrt-heap-chat-2026-10-19.md) instead uses
60.05% more instructions than persistent RRT, concentrated in receive and
callback handling. The Fourcans improvement is workload-specific.

Code is on local branch `experiment/hrrt-heap`, under `hrrt/`. The measured
runtime is frozen at `cbd5bc27440b693cb0b044897d9d6e88b859f1aa`; later Chat and
build-tool additions are separate. Main production runtime remains unchanged.

| Full eight-canister heavy workload | Persistent RRT, selected 623 | Heap HRRT | Existing matched Motoko |
|---|---:|---:|---:|
| Complete returning-entry instructions | 710.155B | 364.588B | 192.094B |
| Ordinary rounds | 149 | 75 | 54 |
| Simulated duration | 89.4 s | 45.0 s | 32.4 s |
| Completed endpoint deliveries/s | 2,013.42 | 4,000.00 | 5,555.56 |
| Committed blocks/s | 308.72 | 613.33 | 851.85 |
| Ordinary physical batch calls | 2,938 | 992 | 1,317 |
| Admission-to-completion p95 | 83.4 s | 27.0 s | 15.6 s |

The Motoko instruction boundary is the same complete-entry observer boundary,
with its own qualified compiler-callback instrumentation. Its existing results
are in the [matched observation](workload-instruction-observation.md) and
[baseline](motoko-baseline-2026-10-18.md). HRRT still uses about **1.90 times**
Motoko's instructions; dropping persistence alone has not closed the gap.

All full runs complete 18,000 root and 1,200 child workflows, 594,000 visits,
202,800 task attempts, 180,000 endpoint deliveries, 27,600 blocks and 360,000 wire
frames. The HRRT runs verify 512 canonical blocks, certificates, callback closure
and zero errors, reoffers or pending tails. Ordinary and observer HRRT placement
and latency match. Persistent RRT's observer takes 150 rounds and 2,924 batches;
the table uses its ordinary run for scheduling metrics.

The smaller three-arrival-round screen uses 22.525B versus 65.730B instructions,
19 versus 20 rounds and 372 versus 421 batches. Its p95 is worse: 8.4 versus
7.8 seconds. That regression remains part of the result.

## What changed

HRRT uses ordinary Rust containers and immutable `Rc` sharing. It has no Store,
persistent resource graph, retained collection, stable memory or KEEP startup.
The transport SDK retains the original Candid wire, executor, callbacks and
timers, with the ordinary Rust allocator. The seven workflow JSON files are
unchanged. Public Candid, reducer rules, replay identities, batch limits,
scheduling, budgets, effect counts and drain checks match selected RRT.

Upgrades are unsupported and discard state; reinstall starts fresh. The archive
fleet and Reader are unported, and archive policies are explicitly rejected.
These workloads have archives disabled. Native coverage and a source review
support the port, but these runs are not general production parity or durability
qualification. See the [behavior and IC review](hrrt-behavior-source-review-2026-10-19.md).

## Remaining population cost

Full HRRT uses 1.619 times tenfold short-run instructions. Its mean `start` cost
rises from 2.477M to 9.730M instructions, contributing 130.547B of the 139.336B
excess. Work also moves between timer and self-call entries as budgets fill.
Separate admission profiling is investigating argument handling, allocator
locality and body work; these totals alone do not identify a cause.

Raw heap Wasm is 3,353,094 bytes versus persistent RRT's 6,061,972 bytes. Full
HRRT ends at 337,117,184 aggregate logical Wasm bytes and zero stable bytes.
Persistent RRT ends at 9,245,818,880 logical Wasm bytes, including its reserved
address space. These are **not live-memory or RSS comparisons**. Both runs use
the same 3 GiB management limit per canister.

## Evidence

The unchanged harness uses PocketIC 16, eight canisters on one application
subnet, 600 ms rounds, 1,000 roots/s for 30 arrival rounds, 1,024-item and
1,900,000-byte batches, a 500M instruction turn budget, concurrency 4,096 and
40 callback units. The short run uses three arrival rounds. Simulated throughput
includes drain and is not a mainnet capacity prediction.

Instruction totals include normal returning endpoint, timer and callback work,
argument/reply processing, allocation, memory tracking and teardown, plus the
matched observer overhead. They exclude trapped executions and replica-only
accounting; these qualified runs have no traps. Cycle charges remain separate.

The [compact packet](qualification/hrrt-heap-ic-2026-10-19/receipt.json) preserves
new raw results, launches, build metadata, comparisons and independent reviews.
All 271 frozen input hashes match committed Git blobs. Existing controls are
referenced by hash, including the explicitly requalified short observer; the
previously lost original raw file is not reused. Build/startup boundaries are
documented [separately](hrrt-heap-ic-build-boundary-2026-10-19.md).
