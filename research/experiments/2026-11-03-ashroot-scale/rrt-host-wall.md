# Existing RRT host-wall context

The final host-wall slowdown remains unresolved. The earlier geometry pair was near-neutral; all three earlier RRT observations cluster together. No new benchmark was run.

| SDK | Start UTC | Primary host s | Whole process host s | Primary / complete simulated s |
|---|---|---:|---:|---:|
| 3606 | 19:14:11 | 229.230 | 439.083 | 28.8 / 29.4 |
| D1 | 19:21:39 | 228.839 | 440.043 | 28.8 / 29.4 |
| 8038 | 19:49:21 | 229.774 | 441.852 | 28.8 / 29.4 |
| 481 | 22:20:08 | 388.960 | 658.181 | 28.8 / 29.4 |

3606→D1: primary−0.17%, process+0.22%.8038→final481: primary+69.28%, process+48.96%. Name omission and the larger reservation do not form a slower cluster in these saved observations. That does not identify the final slowdown’s cause.

The primary timer uses performance.now() around load(), including IC activity, client work and per-round native trace flushing. It excludes setup/install and later inspections/maintenance. Python time.monotonic() measures the complete benchmark process plus its input-hash checks, including setup, trace export, inspection, maintenance and server shutdown; it excludes the strict auditor and outer postchecks. The outer Path/str bug occurred after both timers.

Recorded PocketIC/Node identities, private package bytes, workload flags, benchmark/native-trace/timer source, runner/auditor, compiler and core release profile match. Exact SDK/Wasm sources differ; intentional geometry/remap flags are recorded. Earlier runs did not independently pin the Bun executable hash, so cross-run Bun-binary identity is not asserted.

All runs have44,272 audited trace rows and identical work/round populations. D1 and final481 have exact guest instruction/page parity. Host timing also includes native runtime, tracing, client and I/O costs; those components have no separate timing measurements here.

No contemporaneous system CPU/frequency/thermal/I/O or neighboring-load measurements were captured. Coordinated team quiet periods do not prove whole-host isolation. With one observation per source, existing evidence cannot distinguish environmental variation from a final-source effect. Do not claim overall CPU or host-wall equivalence. Correctness, work, guest instruction and simulated latency checks remain separately passing.

rrt-host-wall-context-01.json records exact source identities, input hashes, full profile/flags, clock definitions, limitations and numeric comparisons. Original frozen results are unchanged.
