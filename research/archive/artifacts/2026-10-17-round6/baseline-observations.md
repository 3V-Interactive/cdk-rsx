# Round 6 baseline observations

Source: accepted `045958` three-trial suite at commit `0ad1dd5d2ebc913f440fab974686982b75f28477`. These existing measurements rank investigation targets; they do not attribute collection work to the allocator or predict candidate savings. No new benchmark was run.

The largest remaining private-backed clear/scan totals justify inspecting repeated pool metadata work; the exact source candidate must establish which work it removes. Ordered fitting inserts remain expensive even when committed allocation does not grow. Small metadata calls expose a shared body/inner gap, but that gap is not an isolated admission bill. Include all sizes and non-target operations to catch shifted costs.

| 100k workload | Retained body / inner | Stable body / inner |
|---|---:|---:|
| map `get_hit_single` | 431,719 / 346,445 | 205,018 / 119,405 |
| map `get_hit_batch32` | 4,538,999 / 4,453,870 | 1,624,236 / 1,538,746 |
| map `put_new_single` | 691,762 / 605,988 | 624,912 / 538,799 |
| hash-map `get_hit_single` | 421,353 / 336,079 | 186,388 / 100,892 |
| hash-map `get_hit_batch32` | 6,648,415 / 6,563,286 | 907,697 / 822,222 |
| hash-map `put_new_single` | 683,129 / 597,355 | 767,309 / 681,199 |
| radix-map `get_hit_single` | 338,791 / 253,901 | 107,895 / 22,655 |
| radix-map `get_hit_batch32` | 4,065,204 / 3,980,314 | 614,714 / 529,592 |
| radix-map `put_new_single` | 749,203 / 663,813 | 838,717 / 752,977 |
| node-store `get-single` | 422,620 / 337,133 | 196,097 / 110,253 |
| node-store `insert-single` | 854,492 / 768,059 | 947,919 / 861,126 |
| deque `get_hit_single` | 257,966 / 173,076 | 258,663 / 173,437 |
| map `len` | 95,449 / 10,559 | 96,429 / 11,216 |

The selected batch32 rows contain 32 operations; single rows contain one. They are separate workloads, not cross-family performance ratios. Body includes scope setup/finalization; inner excludes it; both exclude Candid/host verification. Read workloads execute updates, not actual queries.

Prior round-five combination had three stable NodeStore 10k regressions versus its predecessor: scan-after-removed +1.94865% body, insert-batch +1.66599%, and scan-prefix +1.32857%. Their resulting costs are now part of the accepted 045958 control. Every round-six screen includes 10k, so an improvement at 100k cannot hide this cohort.

| Prepared profile | Families | Cohorts | Cases per trial | Wasms |
|---|---:|---:|---:|---:|
| `all` | 13 | 78 | 2940 | 26 |
| `ordered` | 3 | 18 | 1098 | 6 |
| `metadata` | 9 | 54 | 2238 | 18 |
| `hash` | 2 | 12 | 522 | 4 |

These are complete-catalog profile options, not a requirement to execute all of them. Final source scope determines each lane. Shared pool candidates need nonpool controls; final selected composition always receives all 13 families and three trials.

Exact measured input: [summary.csv](../../../bench/results/2026-10-17-045958/merged/summary.csv), SHA-256 `d20c14f8c37d9e304747ee2a2eb491a82b5fceb5a56de7f89c5a0f1ca3e1268b`. Full provenance is reused through [baseline.json](baseline.json); no measured source or evidence file was copied or rewritten.
