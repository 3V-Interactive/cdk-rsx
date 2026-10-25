# Typed application endpoints: matched wasm32 and wasm64

The wasm32 run passed the same normal typed transfer, three-item checkout and preview workloads as wasm64. At 100,000 accounts and 100,000 inventory entries, retained uses 4.4–5.9% fewer complete-endpoint instructions on wasm32. Stable saves 3.5–10.4%. Ordinary heap saves instructions for transfer/checkout but its distributed preview is 0.80% more expensive; the cycle debit still falls.

## All four controls on wasm32

Each cell is the mean metered instructions **per complete public endpoint**, across all 32 different inputs in the trace. Three trials repeat that trace exactly. The dataset also includes 10,000 historical receipts: 210,000 records across three maps.

| Operation | RSX retained | RSX stable | RSX ordinary heap | Upstream stable |
|---|---|---|---|---|
| transfer | 1,720,675.78 | 2,088,706.31 | 7,880,051.56 | 2,487,449.03 |
| checkout | 2,302,761.16 | 3,038,915.22 | 8,250,979.62 | 3,652,282.62 |
| preview | 1,579,326.03 | 746,135.28 | 7,232,785.75 | 2,699,909.50 |


Arguments, validation, collection work, reply and runtime cleanup are included by the observer after the original generated wrapper returns. Its small instrumentation overhead/prepaid block tail is included; scheduler-only round accounting is outside the counter. These are not body timers or cycle conversions.

## Same SDK, different target width

Negative percentages mean wasm32 costs less than wasm64. All rows use identical SDK/benchmark source, population order, public inputs and business outcomes. The upstream wasm32 original and observed Wasms are byte-identical across campaigns; its complete instruction and cycle samples also match exactly.

| Backend | Operation | wasm32 instructions/call | wasm64 instructions/call | Instruction change | Cycle change |
|---|---|---|---|---|---|
| RSX retained | transfer | 1,720,675.78 | 1,821,762.97 | -5.55% | -18.87% |
| RSX retained | checkout | 2,302,761.16 | 2,408,153.34 | -4.38% | -22.09% |
| RSX retained | preview | 1,579,326.03 | 1,678,105.78 | -5.89% | -17.92% |
| RSX stable | transfer | 2,088,706.31 | 2,189,849.41 | -4.62% | -20.97% |
| RSX stable | checkout | 3,038,915.22 | 3,148,890.16 | -3.49% | -25.34% |
| RSX stable | preview | 746,135.28 | 833,152.28 | -10.44% | -11.18% |
| RSX ordinary heap | transfer | 7,880,051.56 | 8,679,062.91 | -9.21% | -39.65% |
| RSX ordinary heap | checkout | 8,250,979.62 | 8,877,936.12 | -7.06% | -39.08% |
| RSX ordinary heap | preview | 7,232,785.75 | 7,175,316.28 | +0.80% | -34.04% |


Cycle debits are observed independently and reflect target-specific IC pricing plus fixed call costs. A wasm64 call is not simply twice the total cost of the corresponding wasm32 call. Do not subtract the state-dependent no-op as a fixed baseline.

## Independent whole-call cycle debits on wasm32

| Operation | RSX retained | RSX stable | RSX ordinary heap | Upstream stable |
|---|---|---|---|---|
| transfer | 8,264,675.78 | 8,632,706.31 | 14,424,051.56 | 9,031,449.03 |
| checkout | 8,866,761.16 | 9,602,915.22 | 14,814,979.62 | 10,216,282.62 |
| preview | 8,141,326.03 | 7,308,135.28 | 13,794,785.75 | 9,261,909.50 |


## Artifact sizes and committed memory at 100,000

| Backend | Target | Original Wasm bytes | Main capacity bytes | Stable capacity bytes |
|---|---|---|---|---|
| RSX retained | wasm32 | 839,626 | 26,542,080 | 65,536 |
| RSX stable | wasm32 | 868,754 | 18,153,472 | 16,056,320 |
| RSX ordinary heap | wasm32 | 774,067 | 18,153,472 | 65,536 |
| Upstream stable | wasm32 | 638,376 | 1,245,184 | 25,231,360 |
| RSX retained | wasm64 | 888,763 | 26,542,080 | 65,536 |
| RSX stable | wasm64 | 919,667 | 18,153,472 | 16,056,320 |
| RSX ordinary heap | wasm64 | 822,177 | 18,153,472 | 65,536 |


Capacities are committed IC memory, not live payload bytes, allocator headroom, host RAM or transient peaks. Both RSX targets used the existing 14-MiB ordinary-heap arena and the same populated record counts; no larger-heap experimental profile was used. Ordinary heap does not have the durable controls’ upgrade guarantee.

## Qualification and limits

Frozen source `2f1a09e` includes runtime `5d673a2` plus the selected platform/build profile work. Both widths passed eight cohorts (size 100 smoke plus 100,000), 288 intervals and 2,568 measured business calls: **576 intervals and 5,136 measured calls combined**. All outcomes and affected state match independent host models and each other across targets. All 192 three-trial groups repeat instructions/cycles exactly. The 856 additional original-artifact smoke calls match observed actions, outcomes, state and memory.

An independent IC reviewer recomputed the wasm32 initial state and all business transitions, checked every target/counter/artifact/source receipt, then verified the matching wasm64 actions and state, upstream artifact identity and all paired arithmetic. The review found no blocker and confirmed the heap-preview regression.

Each measured sequence follows exactly one ordinary no-op after restored populated state and any recorded setup. No observer query or warmup intervenes between its business calls. One fixed permutation seed independent of population order is reused by the three distributed cases; repeating trials does not add independent inputs.

Targets are validated against the actual parsed Wasm memory type and artifact hashes before installation and reporting. All 325 source hashes match before/build/run and between target campaigns. This qualifies these application calls, not large-address memory, KEEP upgrades, cross-target upgrades, traps or every possible business error. The runtime lane owns lifecycle qualification. These scalar unauthenticated receipt APIs are benchmark fixtures, not production financial services. The whole-call comparisons include runtime/allocation history and do not isolate collection algorithms.

[Wasm32 complete tables](bench-2026-10-18-142546-app-scenarios.md), [wasm64 complete tables](bench-2026-10-18-142908-app-scenarios.md), [paired audit](../../../experiments/2026-10-18-app-targets/paired-audit.json), [wasm32 raw](../../../experiments/2026-10-18-app-targets/wasm32-2026-10-18-143100/results.json.gz), [wasm64 raw](../../../experiments/2026-10-18-app-targets/wasm64-2026-10-18-142908/results.json.gz), and [run instructions](../../docs/bench/app-scenarios/README.md). Compact archives retain hashes, source guards, observer receipts and original-artifact smoke results; Wasm binaries and duplicate worker JSON remain local. Rebuild from the frozen source to verify artifact hashes.
