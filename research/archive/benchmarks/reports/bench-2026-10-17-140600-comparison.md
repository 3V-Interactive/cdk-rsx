# Radix borrowed mutation screen: 140600

**206 improvements, 90 ties and ten regressions in both instruction intervals**, versus accepted `80b18c3` / `114639`. Selected for final combined qualification; final acceptance remains pending. The full 306-case Radix catalog covers 100/10k/100k entries in both placements, including prefix/corpus controls. One candidate trial versus three controls does not establish repeatability.

At 100k entries, cells show **control body/inner → candidate body/inner instructions**. Except the explicitly counted totals, each row is one update; insert32 performs 32 insertions.

| Operation | Retained | Stable |
|---|---:|---:|
| Single hit | 336,830/252,491 (unchanged) | 105,712/21,271 (unchanged) |
| New put | 642,098/556,720 → 625,886/540,508 | 649,503/563,775 → 633,291/547,563 |
| Existing put | 542,267/456,889 → 502,158/416,780 | 391,471/305,743 → 351,362/265,634 |
| Edit existing | 546,644/461,266 → 506,535/421,157 | 560,620/474,892 → 520,511/434,783 |
| Remove hit | 664,457/579,079 → 626,286/540,908 | 754,812/669,084 → 716,641/630,913 |
| Insert32 | 2,817,252/2,731,874 → 2,289,897/2,204,519 | 2,853,183/2,767,573 → 2,341,599/2,255,989 |
| Full iteration | 283,705,095/283,620,756 → 283,604,701/283,520,362 | 300,476,755/300,392,314 → 300,376,361/300,291,920 |
| Full clear (98 updates) | 13,283,412,819/13,275,008,143 → 10,252,095,965/10,243,691,289 | 14,397,521,641/14,389,082,665 → 11,366,204,787/11,357,765,811 |
| Populate (196 updates) | 7,096,466,167/7,079,705,009 → 5,288,113,888/5,271,352,730 | 7,498,072,736/7,481,268,258 → 5,689,719,862/5,672,915,384 |

At 100k, new-put body improves **2.52% retained/2.50% stable**, existing put **7.40%/10.25%**, insert32 **18.72%/17.93%**, population **25.48%/24.12%**, and full clear **22.82%/21.05%**. Full iteration improves only 0.0354%/0.0334%; the displayed single-get control ties. At 10k and 100k each size has 72 wins and 30 ties, with no regressions.

All ten losses are at 100 entries. Population adds **78,697** in both intervals: retained **2,917,420/2,831,819 → 2,996,117/2,910,516** (+2.6975% body/+2.7790% inner), stable body +2.6525%. Insert32 adds **22,240** (+1.4734% retained/+1.4238% stable body); new put/insert/swap each add **695**. [All ten residuals](../../artifacts/2026-10-17-round8/radix-retry/comparison/regressions.csv) are retained.

All **18,360 operation-memory and 120 population-memory metrics tie**. Committed snapshots exclude transient peaks, allocation traffic and dirty pages. [40 native executions passed](../../artifacts/2026-10-17-round8/radix-retry/native-execution.json). The [initial native failure](../../artifacts/2026-10-17-round8/radix/native-execution.json) remains preserved: integer literals inferred `[i32; 16]`, which correctly used an external terminal payload. The [reviewed successor](../../artifacts/2026-10-17-round8/radix-retry/candidate.json) explicitly instantiates `[u8; 16]`; production source and every assertion are unchanged.

The separate matched native [baseline](../../artifacts/2026-10-17-round8/radix-diagnostic/baseline/counts.json) and [candidate diagnostic](../../artifacts/2026-10-17-round8/radix-diagnostic/candidate/counts.json) each cover 12 terminal-mutation subcases: overwrite/insert/remove, root/internal and both placements. Requested write bytes fall by **2,092 per subcase**; read/write request counts, read bytes, opposite-backing write bytes, growth and committed statistics remain unchanged. Selected-backing totals are:

| Native subcases | Before → after requested write bytes |
|---|---:|
| Retained overwrite, root/internal | 2,128 → 36 |
| Retained insert/remove, root/internal | 2,168 → 76 |
| Stable overwrite/insert/remove, root/internal | 2,112 → 20 |

These are native software requests after reopen using VecMemory, not IC metering or page-charge counts. They explain the narrower write, not how much of any IC instruction gain it causes. Ordinary benchmark reads execute inside updates, not queries. Body includes scope entry/finalization; inner excludes it. Both exclude Candid and host verification and are not whole billed-call costs. The 98 clear updates are separate calls, not DTS.

[All instructions](../../artifacts/2026-10-17-round8/radix-retry/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round8/radix-retry/comparison/population-memory.csv) · [raw run](../results/2026-10-17-140600/merged/api.json.gz) · [completed guards](../../artifacts/2026-10-17-round8/radix-retry/completed.json) · [comparison provenance](../../artifacts/2026-10-17-round8/radix-retry/comparison/summary.json).

Comparison SHA-256: `7db32693aff49bd98f2b19bc372acb746cacd0adf00c6f88e5a4a248877ad97d`. Radix source SHA-256: `1a03be0b316f8e24c04978f33a6ab0220537cbb3b11ab5fa8fd46d0d2dc1a1da`.
