# Rejected group-backed hint: ordinary default screen 132653

**14 improvements, 2,638 ties and 288 regressions in both instruction intervals**, versus accepted `80b18c3` / `114639`. Root rejected this group-backed hint design after its separate [configured-hint companion](../../artifacts/2026-10-17-round8/growth-group/core-summary.md). This ordinary screen measures the shared refill machinery and default, unhinted configuration; it does not measure hinted maps or the new policy getter/setter. The complete 2,940-case catalog covers all 13 families, sizes 100/10k/100k and both placements. One candidate trial versus three control trials does not establish repeatability.

At 100k entries, cells show **control body/inner → candidate body/inner instructions**. Except the explicitly counted totals, each row is one update; hit32 performs 32 lookups.

| Operation | Retained | Stable |
|---|---:|---:|
| HashMap: single hit | 257,781/173,323 (unchanged) | 183,985/99,425 (unchanged) |
| HashMap: hit32 | 2,304,680/2,219,950 (unchanged) | 899,572/814,620 (unchanged) |
| HashMap: new put | 438,326/352,564 → 438,340/352,578 | 443,492/357,384 → 443,506/357,398 |
| HashMap: existing put | 436,140/350,378 → 436,153/350,391 | 442,382/356,274 → 442,395/356,287 |
| HashMap: full clear (98 updates) | 586,872,431/578,467,766 (unchanged) | 597,362,057/588,923,504 (unchanged) |
| HashMap: populate (196 updates) | 3,784,809,517/3,767,984,833 → 3,787,058,415/3,770,233,731 | 4,150,776,295/4,133,880,526 → 4,153,052,859/4,136,157,090 |
| Radix: new put | 642,098/556,720 → 642,938/557,560 | 649,503/563,775 → 650,343/564,615 |

The largest relative regression is retained100 Radix new put: **382,321/296,943 → 383,161/297,783**, +840 instructions (+0.21971% body/+0.28288% inner). The largest absolute loss is stable100k HashMap population: **+2,276,564** in each interval (+0.05485% body). All 14 improvements are small HashSet effects; the largest body percentage is retained100 existing insert, **102,162/16,400 → 102,156/16,394** (−6 instructions, −0.005873% body). [All 288 residuals](../../artifacts/2026-10-17-round8/hash-hint/comparison/regressions.csv) remain explicit.

All **177,696 available operation-memory and 1,584 population-memory metrics tie**; respectively 324 and six Bloom cardinality values remain unavailable. Committed snapshots do not measure transient peaks, allocation traffic or dirty pages. [156 native executions passed](../../artifacts/2026-10-17-round8/hash-hint/native-execution.json).

All 78 workers and their source/runtime/cleanup guards succeeded. The initial publication failed because its coverage inventory lacked `HashMap::expected_len` and `HashMap::set_expected_len`; the [original failed receipt](../../artifacts/2026-10-17-round8/hash-hint/completed.json) is preserved. The [reviewed one-run recovery](../../artifacts/2026-10-17-round8/hash-hint/publication-recovery/recovered.json) reassembled exactly the same 2,940 observations with zero discarded samples or canister reruns, retaining every measured source/tool/shard identity. Only the separately identified publication checker/inventory classifies those two APIs outside ordinary timing; dedicated policy timings are not claimed. [Verified success-only journal cleanup](../../artifacts/2026-10-17-round8/hash-hint/publication-recovery/journal-cleanup.json) retained the complete raw outputs and compressed archives.

Reads execute inside updates, not queries. Body includes scope admission/finalization; inner excludes it. Both exclude Candid and host verification and are not whole billed-call costs. The 98 clear updates are separate calls, not DTS. The configured companion uses its own workloads and measurement boundaries; its figures are not combined with this table.

[All instructions](../../artifacts/2026-10-17-round8/hash-hint/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round8/hash-hint/comparison/population-memory.csv) · [raw run](../results/2026-10-17-132653/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round8/hash-hint/candidate.json) · [exact recovery policy](../../artifacts/2026-10-17-round8/hash-hint/publication-recovery/recovery-pin.json) · [comparison provenance](../../artifacts/2026-10-17-round8/hash-hint/comparison/summary.json).

Comparison SHA-256: `c3f0c8cb78e41a0aeb619fbe8de58154cce9dae90ac1f08779a785a8a1f48228`. Measured source-manifest SHA-256: `89b3335393a607b94273e5f7a3080599d0b7aa158b21e99980fd9a8cf4e90b7d`.
