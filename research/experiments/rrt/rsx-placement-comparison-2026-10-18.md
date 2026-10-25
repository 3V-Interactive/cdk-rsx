# Frozen encoded collections: stable versus retained placement

This experiment changes the persistent module placement in the first measured
RSX sources. It uses the same collections and workflow/transport implementation;
it does not select the specialized native retained collections or include later
mainline fixes. Fresh canisters receive each variant. The initial
[Motoko/RSX comparison](rsx-motoko-comparison-2026-10-18.md) records the matching
stable runs and their qualification gaps.

The completed large cases show that **placement alone is nearly neutral**:
heavy eight-cell throughput improves 4.15%, sixteen cells is slightly slower,
and the populated chat case drains in the same number of rounds. The substantial
Fourcans gap requires investigation of the shared collection/runtime machinery;
these measurements do not rank a future native retained implementation.

The [independent audit](matched-large-2026-10-18/rsx-retained-placement-audit.json)
checks all 566 files in the initial source snapshot. Only two Rust files differ:
the chat and Fourcans root constructors substitute `Storage::Retained` for
`Storage::Stable`. Each child constructor receives that placement, and subsequent
module-scoped creation restores its saved placement. Runtime indexes remain
ordinary transient heap structures in both variants.

The [overlay receipt](matched-large-2026-10-18/rsx-retained-placement-overlay.json)
also records removal of unrelated workspace members and Cargo's resulting
lockfile pruning. No retained package version or registry checksum changed;
profiles and dependency declarations are unchanged. These are build-only
adjustments, not hidden application changes. The receipt SHA-256 is
`209fdb4e3161118e21b1a659a1f0d5d2cdf48d9b2ca37d057791f6680e8dba1c`.

Fourcans' final generated Candid is byte-identical between variants. Canonical
build metadata matches for compiler, target, flags, features, profiles and Wasm
transformer. Its only differing metadata fields are the isolated manifest path
and raw Wasm hash. Retained Wasm is 6,337,069 bytes, SHA-256
`e56b58546bde348533ea89e46dc6e854f4119253dca30c22f246f46b074263d1`.
Chat likewise has byte-identical Candid and matching compiler/flags/profiles/
features/transformer metadata. Its retained Wasm is 4,377,460 bytes, SHA-256
`100cb0dd17c19a7d7a05679dfdae3a40d0f31265967231e0138e728910976730`.

The shared harness has acquired optional phase-profile support since the first
stable run. These frozen artifacts do not expose that endpoint, so it issues no
additional IC calls. The feeder, explicit ticks, workload and acceptance checks
remain unchanged. Neither variant in this comparison includes diagnostic probes.

## Four-cell heavy smoke

All variants complete 60 roots and four children, 1,980 graph visits, 600 endpoint
deliveries and 92 business blocks, with no failures, traps or remaining work.
All canonical blocks, published certified tips and execution latencies are
checked. Settings match: 600 ms rounds, 64 frames/batch, 1.9MB batch bytes, 1B
cooperative instruction budget, 512 logical calls and 40 callback units.

| Metric | Fresh Motoko | RSX stable | RSX encoded retained |
| --- | ---: | ---: | ---: |
| Complete drain rounds | 13 | 13 | 13 |
| Physical Reactor batches | 72 | 80 | 80 |
| Observed cycles | 6,609,791,606 | 14,416,462,302 | 14,492,510,904 |
| Completion latency p50 / p95 | 2.4 s / 7.2 s | 3.0 s / 7.2 s | 3.0 s / 7.2 s |

Retained placement alone uses 0.53% more cycles in this small run and has the
same drain shape. Fixed workflow waits constrain this smoke; the larger matched
workloads are needed before judging capacity. Cycles are not instructions, and
no complete Rust asynchronous instruction total is available.

Evidence: [retained smoke](qualification/fourcans-retained-first-small.json.gz),
[stable smoke](qualification/fourcans-rsx-first-small.json.gz),
[Motoko smoke](qualification/fourcans-motoko-final-small.json.gz).

Logical Wasm and stable allocations must be read together when comparing
placement. Reserved lengths are not live payload or resident RAM; in particular
every RSX canister reserves a 1GiB ordinary-heap address prefix. A reduction in
stable allocation after moving data to retained is not itself a memory-efficiency
improvement.

## Heavy workload, eight cells

The full matched heavy workload passes in all variants: 19,200 successful root
and child workflows, 594,000 visits, 180,000 endpoint deliveries and 27,600
blocks, with complete drain and zero traps or rejected admissions.

| Metric | Fresh Motoko | RSX stable | RSX encoded retained |
| --- | ---: | ---: | ---: |
| Full-drain endpoint deliveries/s | 5,555.56 | 746.27 | 777.20 |
| Total rounds / simulated time | 54 / 32.4 s | 402 / 241.2 s | 386 / 231.6 s |
| Physical Reactor batches | 1,317 | 8,994 | 8,800 |
| Observed cycles | 590,236,335,972 | 4,283,553,810,217 | 4,321,642,265,760 |
| Completion latency p50 / p95 | 7.2 s / 15.6 s | 92.4 s / 210.6 s | 80.4 s / 201.6 s |
| Logical Wasm allocation after drain | 2,113,994,752 B | 8,726,773,760 B | 9,505,341,440 B |
| Logical stable allocation after drain | 75,497,472 B | 781,713,408 B | 524,288 B |

Retained improves full-drain throughput by 4.15% here but uses 0.89% more cycles.
The different batch/scheduling shape does not close the gap to Motoko. Limits
match the sixteen-cell case below, with the same total offered work spread over
eight cells. Both arrival windows accumulate backlog; full drain is included.

Evidence: [retained](matched-large-2026-10-18/rsx-retained-first-fourcans-8.json.gz),
[stable](matched-large-2026-10-18/rsx-stable-first-fourcans-8.json.gz),
[Motoko](matched-large-2026-10-18/motoko-fourcans-8.json.gz).

## Heavy workload, sixteen cells

All variants complete the same 18,000 roots and 1,200 children, 594,000 visits,
180,000 endpoint deliveries and 27,600 blocks. Full drain and canonical/certified
block sampling pass, all 19,200 executions succeed, and no traps or rejections
occur. The shared limits are one subnet, 1,000 offered roots/s for thirty 600 ms
arrival rounds, 1,024 frames/batch, 1.9MB bytes, 500M cooperative instructions,
4,096 logical calls and 40 callback units.

| Metric | Fresh Motoko | RSX stable | RSX encoded retained |
| --- | ---: | ---: | ---: |
| Full-drain endpoint deliveries/s | 6,000.00 | 925.93 | 920.25 |
| Total rounds / simulated time | 50 / 30.0 s | 324 / 194.4 s | 326 / 195.6 s |
| Physical Reactor batches | 2,133 | 9,793 | 10,045 |
| Observed cycles | 632,367,520,776 | 4,278,391,851,222 | 4,320,481,342,245 |
| Completion latency p50 / p95 | 5.4 s / 12.6 s | 75.0 s / 164.4 s | 79.8 s / 166.8 s |
| Logical Wasm allocation after drain | 3,221,225,472 B | 17,336,107,008 B | 18,136,170,496 B |
| Logical stable allocation after drain | 150,994,944 B | 816,840,704 B | 1,048,576 B |

Changing placement alone does not resolve the heavy-workload gap. Retained uses
0.98% more cycles and two additional rounds here. It moves payload allocation
out of stable memory, but keeps the same encoded collection/record machinery;
this is not a benchmark of specialized native retained structures. Neither the
stable allocation reduction nor the logical Wasm growth measures live payload.

Evidence: [retained](matched-large-2026-10-18/rsx-retained-first-fourcans-16.json.gz),
[stable](matched-large-2026-10-18/rsx-stable-first-fourcans-16.json.gz),
[Motoko](matched-large-2026-10-18/motoko-fourcans-16.json.gz).

## Chat smoke, four cells over two subnets

All three variants populate 256 users, 16 channels and 757 memberships, then
complete the same 66 sends, including four DMs and four sender copies. Every
retained message is checked; all queues drain without failures or traps. This
two-round arrival window is not a sustained-throughput qualification.

| Metric | Fresh Motoko | RSX stable | RSX encoded retained |
| --- | ---: | ---: | ---: |
| Complete drain rounds | 6 | 7 | 7 |
| Physical Reactor batches | 20 | 19 | 19 |
| Observed cycles | 1,986,745,856 | 2,189,063,936 | 2,183,463,424 |

Retained uses 0.26% fewer cycles here, with the same shape as stable. Evidence:
[retained chat](qualification/chat-retained-first-small.json.gz),
[stable chat](qualification/chat-rsx-final-small.json.gz),
[Motoko chat](current-control-smoke-2026-10-18/chat-common-harness.json.gz).
The frozen artifact's separate Rechain settings-name inspection mismatch remains;
a workload pass does not imply all fifteen source API checks pass.

## Chat, 100,000 users and sixty-four cells

Each variant populates 100,000 users, 2,000 channels and 300,182 memberships.
The same 40 warmup plus 80 measured rounds offer 2,000 sends/s in total, with
333 ms rounds, seed 42, 128-byte bodies, the 95% channel/5% DM mix, 1,024 frames,
1.9MB batch bytes, a 500M cooperative budget, 4,096 logical calls and 130 Reactor
callback units. All variants pass the finite-window criterion and then drain.
This load point is not a saturation-capacity comparison.

| Metric | Fresh Motoko | RSX stable | RSX encoded retained |
| --- | ---: | ---: | ---: |
| Measured unique destination commits/s | 1,999.32 | 1,996.77 | 1,996.70 |
| Total rounds / simulated time | 127 / 42.291 s | 129 / 42.957 s | 129 / 42.957 s |
| Measured backlog, start → end | 1,912 → 1,891 | 2,806 → 2,829 | 2,807 → 2,823 |
| Physical Reactor batches | 110,179 | 114,754 | 114,736 |
| Observed cycles | 5,861,785,483,520 | 6,083,545,048,320 | 6,048,162,756,096 |
| Measured mean commit latency | 754.42 ms | 834.64 ms | 834.97 ms |
| Measured p95 histogram upper bound | 2,400 ms | 2,400 ms | 2,400 ms |
| Logical Wasm allocation after drain | 12,614,369,280 B | 69,003,640,832 B | 69,701,992,448 B |
| Logical stable allocation after drain | 25,165,824 B | 773,849,088 B | 4,194,304 B |

Retained uses 0.58% fewer cycles than stable, with the same drain shape and
essentially equal latency. All 79,920 sends commit and complete their workflows,
including 75,924 channel messages, 3,996 DMs and 3,996 sender copies. All variants
observe 9,037 evictions, check 233 retained sampled messages and account for 24
evicted samples, with zero failed/rejected work or traps and empty final queues.
Their separate source API qualification gaps remain unchanged.

Evidence: [retained](matched-large-2026-10-18/rsx-retained-first-chat-100k-250.json.gz),
[stable](matched-large-2026-10-18/rsx-stable-first-chat-100k-250.json.gz),
[Motoko](matched-large-2026-10-18/motoko-chat-100k-250.json.gz).
Each chat result has an adjacent `*.harness.json.gz` with its exact captured
runner source, verified against the result's hashes.
