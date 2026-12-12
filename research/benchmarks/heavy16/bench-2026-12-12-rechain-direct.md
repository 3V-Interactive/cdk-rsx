# Rechain direct stable history on Heavy16

Local experiment on 2026-12-12. The two builds share the same Rechain
record contract and the same [Heavy16 workload](../../../benches/rrt/README.md).
The control keeps each block in Nyxus. The candidate binds a
[direct Hylix history](../../../cdk-rsx/crates/cdk-rsx-rechain/README.md#direct-stable-recording)
and keeps chain metadata in Nyxus. Neither build has a later archive move.

## What was measured

Two fresh local sessions ran sequentially against the pinned PocketIC
executable. Each used sixteen same-subnet canisters, 30 arrival rounds
of 600 ms, 1,000 offered roots/s, 1,024-item batches capped at 1.9 MB,
500 million instructions per turn, 4,096 concurrent workflows, 40 callback
permits and complete native memory traces. The clocks below use simulated
time. Host compilation and trace processing are excluded.

Both audits passed. Each completed 18,000 root workflows and 1,200 child
workflows with 594,000 steps, 202,800 task attempts, 180,000 endpoint
messages, 27,600 dispatches and 360,000 Wire items. There were no rejected
ingresses, reoffered frames or traps. Each audit verified 1,024 canonical
blocks. The trace contained no separately reported inspection executions.

| Quantity | Nyxus | Direct Hylix |
| --- | ---: | ---: |
| Replicated executions | 25,041 | 25,041 |
| Replicated instructions | 94,815,546,492 | 96,214,788,963 |
| Heap regions accessed | 317,201 | 321,871 |
| Heap regions dirtied | 280,141 | 280,230 |
| Stable regions dirtied | 0 | 1,704 |
| Executions writing stable memory | 0 | 473 |
| Query instructions including verification | 8,908,391,156 | 8,950,315,881 |
| Physical calls | 2,418 | 2,418 |
| Simulated rounds including maintenance | 48 | 48 |
| Simulation duration in ms | 28,800 | 28,800 |
| Workflow p50 in ms | 4,800 | 4,800 |
| Workflow p95 in ms | 11,400 | 11,400 |
| Heap capacity after drain in bytes | 504,365,056 | 504,365,056 |
| Stable capacity after drain in bytes | 0 | 18,874,368 |
| Cycles including maintenance | 365,387,871,984 | 368,186,356,926 |
| Trace entries audited | 44,216 | 44,216 |

The trace counts 64 KiB regions per execution. It counts a region again
when a later execution writes it. To count the stable column, sum
`end - start` over the half-open `stable_dirty_pages` ranges in every
measured execution in every completed trace shard. Use the same replicated
filter as [summarizeTrace](../../../tests/pocketic/native-memory-trace.mjs).
The standard audit's `dirty64` covers the Wasm heap. Both figures are
distinct from the scheduler's changed 4 KiB page accounting. The memory
sizes are fleet totals after drain. They measure grown capacity and
include allocator space. They do not measure live payload or host RAM.

The direct build used **1.48% more replicated instructions** and 0.77%
more cycles. Median, p95 and maximum workflow latency matched. Grown heap
capacity was unchanged. The direct build grew 18 MiB of stable capacity
across the fleet. Its heap dirty count rose by 89 regions (0.03%) and
another 1,704 stable region writes occurred in 473 executions. All 473
were internal timer executor invocations. The heap footprint of repeated
execution includes live application state, transient work and the Hylix
working set. This comparison shows no overall reduction in dirty regions.

| Execution | Replicated instruction change | Dirty heap region change | Dirty stable region change |
| --- | ---: | ---: | ---: |
| Ingress start | +20,549,570 | −2 | 0 |
| Global timer | +39,676,600 | −4 | 0 |
| Timer executor | +995,480,882 | −505 | +1,704 |
| Callbacks combined | +62,507,564 | +38 | 0 |
| Reactor receive | +281,027,855 | +562 | 0 |

Together these add 1,399,242,471 replicated instructions. There were
19,175 query executions per build. Their instruction cost rose by 0.47%.

This workload has no second serialization and local archive exchange to
eliminate. A workload that currently copies an older heap prefix to
stable storage should compare over multiple complete retention cycles,
including the old transfer work, while preserving all recorded bytes,
outcomes and query semantics. A history of large reducer batches has a
different distribution of blob sizes, page reuse and index costs.

## Correctness checks

The [installed probe](../../../tests/canisters/rechain-stable-probe/README.md)
verified payload bytes in stable memory immediately after the first update
and after a 70,000-byte body. A failing listener after a 140,000-byte append
left the entire prior stable image and record count intact. Populated
same-image KEEP preserved both records. The next append used index 2 and
the fourth returned the configured full condition with an unchanged image.
The native tests covered parity with Nyxus across map splits, multiple
chains, prefix retirement, private disclosure, bounded scanning,
reconfiguration, unrecorded actions and cross-segment bytes.

These checks cover a fresh owner, same-image upgrade and the tested
workload. An existing retained owner cannot switch types in place.
No SDK release KEEP chain or application migration was attempted.

## Reproduction and identities

Use each revision in a separate clean checkout with its own target
directory and installed test and benchmark dependencies. Run the
[canonical commands](../../../benches/rrt/README.md) with a fresh artifact
and result directory. Export `CDK_RSX_WIRE_RUNTIME` from the artifact's
manifest before running both the benchmark and the post-run audit. For
the control the first standalone audit lacked that export. The workload
and source checks had completed. The unchanged auditor passed on those
same captures after selecting the generated runtime.

* SDK base `cbfad3116cd9a2e02cb1184921330a333405b5c2` (0.1.3).
* Runtime implementation `11615458490515ee1819d3baa6be7596c21dbf61`. The control predates the 4 KiB chunking change in the unused stable writer. The candidate's additional commits wire the benchmark actor to the stable provider. The benchmark branch is kept separate from the SDK change.
* Pinned PocketIC SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
* Installed probe Wasm SHA-256 `742fd1ea0312254f633664cd85b460cf2473dce29ef3f71561dab701090317a0`.
* Retained revision `c6d4b82e5752c7341f41d71dfcd39ca0f9139ef6`
  * Wasm SHA-256 `e4e4c57e172278376ebe90f09a0239891814b86e5c7b5d502f6f743e5b9dea2e`
  * Source closure SHA-256 `deef607036d68e77e4148c5b6c72b91fac2dc0ddce87a7817fe5d7ebdc4dcdc5`
  * Raw result SHA-256 `0634831c023dcd5dc762d83c96d8256f5159800efeb43d7ab29bf8f650ff54fd`
* Direct revision `4509622ddcc0a5dfa3c424dc02873f9c0a908a7c`
  * Wasm SHA-256 `8f926f9f4353c0a429359ec56d9f0d626ca0db89e7b99f8f474147d97edf4c21`
  * Source closure SHA-256 `0d2a54aa013a6657f6299679703dc051bb31db4cfea1c977344a1ccf42121e26`
  * Raw result SHA-256 `21b009d6e584c9aacc88cad78b02bf0e443bef6dfbba3f5dc47bcfdcc86cc9c8`
