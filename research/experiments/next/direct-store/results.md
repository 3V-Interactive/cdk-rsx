# Direct Store results

Three identical instruction-count trials per case on the pinned PocketIC 16 binary. Each authority cohort has 168 timed case rows, 2,592 construction-message rows and 12 final statistics records. Controls are byte-algorithm-identical across the two cohorts; the current Store counter observations are also identical between cohorts. See [protocol and limitations](README.md).

## Construction

| Population | Collection | Current instr/insert | Dense40 instr/insert | Speedup | Dense16 instr/insert | Speedup |
|---:|---|---:|---:|---:|---:|---:|
| 10,000 | map_build | 124,077.1 | 83,981.9 | 1.48× | 83,971.6 | 1.48× |
| 10,000 | deque_build | 10,227.9 | 6,251.1 | 1.64× | 6,250.9 | 1.64× |
| 100,000 | map_build | 160,315.3 | 109,083.8 | 1.47× | 108,760.6 | 1.47× |
| 100,000 | deque_build | 10,954.4 | 6,537.4 | 1.68× | 6,489.7 | 1.69× |

## 32 operations per pass at 100,000 entries

Instructions per operation. Second pass repeats the same read addresses; it is not uniformly an identical warm workload for mutations.

| Operation | Current first / second | Dense40 first / second | Speedup first / second | Dense16 first / second | Speedup first / second |
|---|---:|---:|---:|---:|---:|
| map_hit | 173,037.2 / 35,537.2 | 154,835.2 / 12,335.2 | 1.12× / 2.88× | 147,316.2 / 12,316.2 | 1.17× / 2.89× |
| deque_get | 45,673.0 / 20,673.0 | 30,124.8 / 2,624.8 | 1.52× / 7.88× | 27,586.8 / 2,586.8 | 1.66× / 7.99× |
| map_replace | 374,875.9 / 127,375.9 | 343,640.9 / 91,140.9 | 1.09× / 1.40× | 336,129.9 / 91,129.9 | 1.12× / 1.40× |
| deque_append | 35,523.3 / 8,091.7 | 29,977.3 / 4,977.3 | 1.19× / 1.63× | 29,976.8 / 4,976.8 | 1.19× / 1.63× |
| map_delete_reinsert | 648,245.7 / 354,525.4 | 542,508.4 / 266,727.4 | 1.19× / 1.33× | 534,941.9 / 266,662.4 | 1.21× / 1.33× |
| deque_pop_push | 24,428.8 / 11,928.8 | 23,833.7 / 8,833.7 | 1.02× / 1.35× | 23,835.7 / 8,835.7 | 1.02× / 1.35× |

## Logical backing and reuse

The Dense table reserves 2 MiB before payloads; reserved bytes are included below. Resource vectors and allocator controls in runtime heap are excluded from these backing lengths. These are paired Map-plus-Deque states, not each collection in isolation. Dense allocation-byte/block counters returned as 0 in raw stats are unavailable metrics, not zero allocations.

| Population | Current logical bytes | Dense40 logical bytes | Dense16 logical bytes | Dense40 / Dense16 pool reuses |
|---:|---:|---:|---:|---:|
| 10,000 | 2,138,112 | 3,157,632 | 3,157,632 | 344 / 344 |
| 100,000 | 10,625,024 | 12,411,008 | 12,411,008 | 3,688 / 3,688 |

## Native source-region footprint

Distinct requested 64 KiB backing regions for 32 operations in one scope; runtime metadata pages and transient memory are excluded. These are structural traces, not measured replica fault counts.

| Population | Operation | Current | Dense40 | Dense16 |
|---:|---|---:|---:|---:|
| 10,000 | map_hit | 13 | 13 | 13 |
| 10,000 | deque_get | 8 | 8 | 8 |
| 10,000 | map_replace | 13 | 13 | 13 |
| 100,000 | map_hit | 55 | 57 | 54 |
| 100,000 | deque_get | 10 | 11 | 10 |
| 100,000 | map_replace | 55 | 57 | 54 |

For every measured 1- and 32-operation Map/Deque read case, the first-minus-second instruction difference is exactly `80,000 * distinct backing regions` in the matching native trace. At 100k entries, the current Map batch has 55 regions (4.4 million differential instructions) and Dense16 has 54 (4.32 million). This is strong attribution for this paired fixture, consistent with the independent raw-region probe; it is not a measured physical-fault counter or a universal tariff for other access patterns.

Dense cuts shared CPU cost substantially for reads, but does not make the existing encoded collection representation a direct-object design. Compressing authority40→16 saves three backing regions in the 100k Map fixture, while most of its node/slab footprint remains. Construction improves roughly 1.5–1.7×; the much larger warm-read wins shrink on first access. The experiment does not justify shipping Dense as-is or promising those factors for complete applications.

Artifacts: [40-byte authority](artifacts/authority40/results.json), [16-byte authority](artifacts/authority16/results.json), [source/build provenance](artifacts/manifest.json).
