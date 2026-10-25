# Motoko chat baseline — 100,000 users

The freshly built Motoko chat control passed the original workload's finite-window
qualification at **1,999.32 unique destination commits/s**, with 2,000 messages/s
offered across eight application subnets. All **79,920 admitted messages** later
committed and completed their workflows, with no failed calls, rejected
admissions or traps. This is a measured load point, not maximum capacity or a
mainnet throughput prediction.

The [complete result](matched-large-2026-10-18/motoko-chat-100k-250.json.gz)
and [captured harness](matched-large-2026-10-18/motoko-chat-100k-250.harness.json.gz)
preserve the active runner, build/server identity, population, per-round
counters, retention checks and management memory snapshots. It was measured
from 2026-10-18T18:43:42.423Z using the shared `bench/chat-rsx` runner.

| Setting | Value |
| --- | --- |
| Topology | 64 canisters, 8 application subnets × 8 canisters |
| Populated state | 100,000 users; 2,000 channels; 300,182 memberships |
| Users active in this trial | 54,712 |
| Workload | Seed 42; 128-byte bodies; 95% channel posts / 5% DMs |
| Client calls | One authenticated ingress update per message |
| Offered rate | 250 messages/s/subnet; 2,000 total |
| Timing | 333 ms/round; 40 warmup + 80 measured arrival rounds, then full drain |
| Reactor batch limits | 1,024 frames; 1,900,000 bytes |
| Cooperative instruction budget | 500,000,000 |
| Concurrency / callback units | 4,096 logical calls / 130 Reactor units |
| Replica | PocketIC16, normal limits, DTS enabled, no benchmarking overrides |

| Result | Value |
| --- | ---: |
| Unique commits/s, measured 26.64 s window | **1,999.32** |
| Workflow completions/s, measured window | 2,000.79 |
| Pending workflows at measured-window boundaries | 1,912 → 1,891 |
| Unique commits/s including warmup and complete drain | 1,889.76 |
| Total rounds / simulated duration | 127 / 42.291 s |
| Additional drain after arrivals | 7 rounds / 2.331 s |
| Host wall duration of load | 383.467 s |
| Admitted / committed / completed | 79,920 / 79,920 / 79,920 |
| Channel posts / DMs | 75,924 / 3,996 |
| Additional sender DM copies | 3,996 |
| History evictions | 9,037 |
| Physical Reactor batch calls | 110,179 |
| Observed cycle debit | 5,861,785,483,520 |
| Mean admission-to-commit latency, measured window | 754.42 ms |
| Histogram p50 / p95 upper bounds, measured window | ≤1,200 ms / ≤2,400 ms |
| Rejections / failures / traps / final pending work | 0 / 0 / 0 / 0 |

The measured interval can finish workflows admitted during warmup; this explains
a completion rate slightly above the offered rate. The finite-window criterion
checks throughput, backlog growth and slope, latency, absence of errors, and
eventual complete drain. Longer trials and higher offered rates are needed to
determine capacity. The historical 3,000/subnet target has not yet been rerun in
this current-source baseline.

Verification reconciles all global commit/mix counters and checks sampled
outcomes and row contents: 257 messages sampled, 233 still retained and checked,
24 correctly absent after retention eviction, 159 history windows checked,
zero pruned sampled workflow results, and no trap logs on all 64 canisters.
This does not claim a full content scan of all 79,920 messages. Histories begin
empty after user/channel/membership population and the load exercises eviction.

| Memory, summed across 64 canisters | After population | After load and drain |
| --- | ---: | ---: |
| Logical allocated Wasm bytes | 1,879,375,872 | 12,614,369,280 |
| Logical stable bytes | 25,165,824 | 25,165,824 |
| Management total memory bytes | 1,954,526,464 | 12,689,519,872 |

These management calls occur outside measured load. Logical allocation is not
live application bytes or resident host RAM. After drain, Motoko's separate
summed RTS `heapBytes` observation is 1,949,257,416 bytes. The report's `final`
heap field is a delta from population, so it must not be mistaken for that
absolute observation. The raw Wasm artifact is 3,214,752 bytes per canister.

The source RTS lifetime instruction delta is **1,437,286,609,158**, including
completed-message mutator and GC accounting. It is not interchangeable with a
Rust endpoint timer or exact replica round accounting. Rust full asynchronous
instruction totals remain unavailable until timers and callbacks are observed;
cycles are reported separately without conversion.

| Provenance | SHA-256 |
| --- | --- |
| Motoko chat Wasm, memory64 | `1429db2bd5e7fa26edc838c6471c1ac1d722bbec034b314241ba39873b85ab24` |
| PocketIC16 server | `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792` |

The build uses the same frozen compiler, dependencies and source inventory as
the [current controls](current-control-smoke-2026-10-18/README.md). Rust should
run the identical population, topology, payload, offered load and verification
before a comparison is reported.
