# RRT Heavy16 Tripwire experiment — 2026-10-29

The full Tripwire workload port completed and both auditors passed, but total
instruction cost increased **7.34%**. Keep this experiment separate; it was not
merged into the main RRT or SDK. No further tuning runs were started.

| Complete workload + maintenance | Wire control | Tripwire candidate | Change |
|---|---:|---:|---:|
| Total instructions, including heap fees | 93,843,009,985 | 100,727,093,859 | +7.34% |
| Included heap-page instructions | 47,376,480,000 | 52,604,800,000 | +11.04% |
| Remaining instructions by subtraction | 46,466,529,985 | 48,122,293,859 | +3.56% |
| Accessed 64 KiB pages, summed over entries | 317,459 | 360,185 | +13.46% |
| Dirty 64 KiB pages, summed over entries | 274,747 | 297,375 | +8.24% |
| Model completion clock | 29,400 ms | 29,400 ms | same |
| Root latency p50 / p95 / max | 4,800 / 12,600 / 19,200 ms | 4,800 / 12,600 / 19,200 ms | same |
| Workflow latency p50 / p95 / max | 4,800 / 11,400 / 18,600 ms | 4,800 / 11,400 / 18,600 ms | same |
| Admission queue p50 / p95 / max | 600 / 600 / 1,200 ms | 600 / 600 / 1,200 ms | same |
| Physical peer calls | 2,434 | 2,422 | -0.49% |
| Wasm / stable memory after drain | 269,484,032 / 0 B | 269,484,032 / 0 B | same |

The heap-page component accounts for 75.95%
of the additional instructions. Remaining instructions include runtime and API
costs; they are not a CPU-only counter. The 29.4-second model clock is not host
wall time: full harness processes took 489.07s and
540.51s, including setup, trace export and validation.

Both runs completed exactly 18,000 roots, 1,200 children, 594,000 workflow steps,
202,800 task attempts, 180,000 endpoint messages, 27,600 dispatches and 360,000
protocol items, with zero rejected ingress, reoffered frames or traps. Each run
verified 1,024 sampled canonical blocks and certificates. The same pinned
PocketIC, ordinary instruction limits, Heavy16 mix, budgets and complete native
entry/page tracing were used. There were no body or page-profile Wasm probes.

The port changes admission, Reactor batch/ACK/turn, concrete workflow and
coordination payloads, persisted action/identity bytes and Rechain header
encoding. It uses finite compiled schemas and lazy payload reads into final
Nyxus allocations. Observer/status/control endpoints and root construction
remain Wire. Changed routes have no old-format decoder fallback. No workflow,
reducer, ACK, backlog, budget or scheduling policy was deliberately changed.

Native behavior/recovery tests, host commitment tests and native/host header
byte checks passed before the full runtime run. Both process receipts confirm
unchanged source, both audits are PASS, and both owned servers were closed.

| Source identity | Wire control | Tripwire candidate |
|---|---|---|
| Commit | `8bb33f9009cd03800592590d545de779b50fabea` | `e5a830308f73e76b6d74def7a20195bb839047f9` |
| Wasm SHA-256 | `6930501c2d0e1e6c70b836a61fd91f7194f077188aeb528b97099971612fad23` | `04651408df266006f026aaef8f73eb0e7e9ba19963fe08c1183f30fd3fba3071` |
| SDK commit, both runs | `fe0bd48d72c939c81a5babd545b6d72027561d87` | same |

The candidate remains on branch `experiment/tripwire-heavy16-20261029`.
[comparison.json](comparison.json) contains exact metrics and hashes;
[source.patch](source.patch) preserves the experiment relative to the control.
Each lane directory contains audit, launch, process, artifact and canonical
source receipts, including the small compressed source archive. Candidate
native-exported header and ingress layouts are also retained.

**This is not a standalone trace archive.** Raw trace shards, executable
artifacts and full runtime packets remain local. [local-references.json](local-references.json)
records their absolute paths, source identities and file/index hashes. It does
not claim that the copied receipts alone can replay the complete trace audit.
