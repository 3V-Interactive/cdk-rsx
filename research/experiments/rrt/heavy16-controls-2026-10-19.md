# Matched sixteen-canister control before region integration

The selected RRT implementation still needs a substantial reduction in workflow
processing cost. Fresh full-workload measurements put it at 534.80 billion
instructions versus Motoko's 202.44 billion. These are complete successful
returning entry measurements, including wrappers, callbacks and metered memory
tracking, not cycle charges or isolated collection timings.

| Measurement | Selected RRT | Motoko |
| --- | ---: | ---: |
| Primary complete-entry instructions | 534,798,757,204 | 202,444,990,872 |
| Primary simulated duration | 51.0 s | 30.0 s |
| Endpoint deliveries / simulated second | 3,529.41 | 6,000.00 |
| Blocks / simulated second | 541.18 | 920.00 |
| Completion latency p50 / p95 / maximum | 32.4 / 44.4 / 47.4 s | 5.4 / 12.6 / 22.8 s |
| Physical peer batches | 2,558 | 2,133 |
| Subsequent publication/maintenance rounds | 1 | 0 |
| Subsequent instructions | 10,810,665 | 0 |
| Instructions including measured tail | 534,809,567,869 | 202,444,990,872 |
| Simulated duration including measured tail | 51.6 s | 30.0 s |

Both finish 18,000 root and 1,200 child workflows, 594,000 visits, 202,800
attempts, 180,000 endpoint deliveries, 27,600 blocks and 360,000 wire items.
There are no traps, rejected admissions or reoffered frames. All 1,024 canonical
block samples pass. After the measured tail, all sixteen final published block
indices are 1,724 and their final hashes verify.

The primary interval is unchanged: global ingress of 1,000 roots/s for thirty
600 ms rounds, then normal drain. Both use sixteen canisters on one application
subnet, a 500 million instruction turn budget, concurrency 4,096, batches of
1,024 items / 1.9 MB, and forty callback permits. This is simulated PocketIC
throughput, not a mainnet or host-wall throughput claim. The historical roughly
6,500 messages/s growing-backlog result is a different measurement.

## Where the selected RRT cost goes

| Complete entry category | Instructions | Share of primary total |
| --- | ---: | ---: |
| Reactor workflow-processing turn | 386,891,610,129 | 72.34% |
| Public workflow admission (`start`) | 92,135,097,616 | 17.23% |
| Peer batch receive | 28,245,223,041 | 5.28% |
| Timer executor | 15,458,706,831 | 2.89% |
| SDK reply/reject callbacks | 11,466,530,334 | 2.14% |
| Global timer and timer-scope callbacks | 601,589,253 | 0.11% |

These categories contain interpretation, reducers, storage, allocation, codecs
and IC memory tracking. They do not isolate a Store-only cost. The new combined
region candidate must improve this real workload; its native scalar probe is
diagnostic evidence, not the selection criterion.

## Measurement boundary and reproducibility

Main host commit `6a270569` measures normal publication and maintenance before
calling management `canister_status` for memory snapshots. Those management
calls can advance replica execution, so inspecting memory first would hide some
tail work. No forced collector, pruning, flush or new application calls are
introduced. The tail uses ordinary 600 ms ticks, is bounded, and fails if required
work does not finish. A memory snapshot taken afterwards is administrative and
outside both measured intervals.

Complete-entry Counter0 totals include the observer's small overhead. They exclude
queries, uncommitted trapped execution and replica-only accounting. Ordinary and
observed RRT arms have identical placement, work, latency and one-round tail.
The earlier run without explicit tail produced exactly the same primary RRT
total and 85-round schedule. Motoko's fresh observer matches all fifty rounds and
final non-RTS state of its qualified ordinary control. Its RTS lifetime counter
is reported separately and is not substituted for the outer-entry count.

Finishing this tail proves publication and exposed scheduled maintenance have
finished. It does not assert that every unreachable byte has been physically
collected. Motoko exposes no collector phase/debt here. Region candidates expose
their seven engines' collection state; below-threshold lazy debt remains visible
without forcing a different collection policy.

Qualified RRT source is `0c34661c` (the selected cached-Wake change), imported
on main as `d6157f95`. The immutable ordinary Wasm SHA-256 is
`87285fc4bc4a082eeb09b1ecb0d6168f2b857d82fcfbf5b70da7c3b45a60faa4`;
the observer is
`5830672fe8f0c2cf34897660c0e6d01fe55629a964550877c581cd1d9d135a56`.
Both reuse qualified artifacts without recompilation. Host/source guards stayed
unchanged and both owned processes exited successfully.

Raw evidence is in the repository's ignored `rrt/tmp/perf-round8/`:

| Result directory | Raw JSON SHA-256 |
| --- | --- |
| `rrt-wake-tail-full-ordinary-16` | `38639b3d2118079c25e3061a7318c083e851af5037ba8b16eb0e10c84226d1f9` |
| `rrt-wake-tail-full-observer-16` | `0ef9455b426f19b67527a00431486db963aa88115903dcb8bd1611f2a765c2f8` |
| `motoko-outer-full-16-v2` | `f2c8f1ce5dc2abbf621a526877d0ea18718559935e0fe3ba8fc048bdbe72b472` |

The runner is `run-control16-tail.py`; each output directory contains its launch
and process receipt. Motoko's artifact/source pins and callback closure are in
the [compact receipt](qualification/motoko-outer16-2026-10-19/receipt.json), with
a reproducible [accounting audit](qualification/motoko-outer16-2026-10-19/audit.py).
Root independently reran that audit successfully. PocketIC 16 binary SHA-256:
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
