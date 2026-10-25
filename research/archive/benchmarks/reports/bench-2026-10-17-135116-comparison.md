# Packed Hash mutation screen: 135116

**144 improvements, 306 ties and 72 regressions in both instruction intervals**, versus accepted `80b18c3` / `114639`. This v4 screen changes fitting inline Hash mutations only; no hint or Store change is included. Selected for combined qualification; final acceptance remains pending. The complete 522-case HashMap/HashSet catalog covers 100, 10k and 100k entries in both placements. One candidate trial versus three control trials does not establish repeatability.

At 100k entries, cells show **control body/inner → candidate body/inner instructions**. Except the explicitly counted totals, each row is one update; insert32 performs 32 insertions.

| Operation | Retained | Stable |
|---|---:|---:|
| HashMap: hit | 257,781/173,323 (unchanged) | 183,985/99,425 (unchanged) |
| HashMap: miss | 258,394/173,936 (unchanged) | 184,598/100,038 (unchanged) |
| HashMap: new put | 438,326/352,564 → 422,656/336,894 | 443,492/357,384 → 429,331/343,223 |
| HashMap: existing put | 436,140/350,378 → 420,910/335,148 | 442,382/356,274 → 427,678/341,570 |
| HashMap: edit existing | 437,838/352,076 → 422,280/336,518 | 444,080/357,972 → 429,048/342,940 |
| HashMap: insert32 | 6,086,659/6,001,042 → 5,624,895/5,539,278 | 6,337,951/6,251,992 → 5,867,702/5,781,743 |
| HashMap: full iteration | 126,971,106/126,886,648 (unchanged) | 133,748,332/133,663,772 (unchanged) |
| HashMap: full clear (98 updates) | 586,872,431/578,467,766 → 586,889,033/578,484,368 | 597,362,057/588,923,504 → 597,379,737/588,941,184 |
| HashMap: populate (196 updates) | 3,784,809,517/3,767,984,833 → 2,474,166,353/2,457,341,669 | 4,150,776,295/4,133,880,526 → 2,799,969,308/2,783,073,539 |
| HashSet: new insert | 438,556/352,794 → 422,911/337,149 | 443,733/357,625 → 429,586/343,478 |
| HashSet: existing insert | 269,570/183,808 → 259,678/173,916 | 195,916/109,808 → 186,539/100,431 |
| HashSet: insert32 | 6,070,623/5,985,006 → 5,610,063/5,524,446 | 6,321,926/6,235,967 → 5,852,870/5,766,911 |
| HashSet: populate (196 updates) | 3,739,053,330/3,722,249,470 → 2,432,076,487/2,415,272,627 | 4,102,390,360/4,085,515,415 → 2,757,960,240/2,741,085,295 |

At 100k, HashMap new-put body improves **3.57% retained/3.19% stable**, existing put **3.49%/3.32%**, and edit existing **3.55%/3.38%**. Insert32 improves **7.59%/7.42%** in both families. Population improves **34.63%/32.54%** for HashMap and **34.95%/32.77%** for HashSet. Single hit/miss, hit32/contains32, prefix32 and full-iteration controls are unchanged at all three sizes. These are measured workload gains, not per-instruction or charged-region attribution.

Worst body percentage: retained100 HashMap take-hit, **188,200/102,438 → 188,364/102,602**, +164 (+0.08714% body/+0.16010% inner). Worst inner percentage: retained100 take-miss, **101,972/16,210 → 102,039/16,277**, +67 (+0.06570% body/+0.41333% inner). Largest absolute loss: stable100k HashMap full clear, **+17,680** in both intervals across 98 updates (+0.002960% body). [All 72 residuals](../../artifacts/2026-10-17-round8/hash-packed-retry/comparison/regressions.csv) remain available.

All **31,320 operation-memory and 240 population-memory metrics tie**, including allocated bytes and backing capacities. These committed snapshots do not measure transient peaks, allocation traffic or dirty pages. [58 native executions passed](../../artifacts/2026-10-17-round8/hash-packed-retry/native-execution.json); [source/runtime guards and cleanup closed](../../artifacts/2026-10-17-round8/hash-packed-retry/completed.json). Scalar IC measurements do not establish performance for every supported inline object layout.

The [v2 failed native attempt and backtrace](../../artifacts/2026-10-17-round8/hash-packed/candidate.json) remain recorded. The [unbuilt v3 test replacement was rejected](../../../experiments/2026-10-17-round8/hash/packed/v3/REJECTED.md). [V4 corrects only the returned-error test boundary](../../../experiments/2026-10-17-round8/hash/packed/v4/manifest.json), catching the deliberate error inside the Store write scope; its production source is byte-identical to v2. No failed attempt is counted as a passing execution.

Reads execute inside updates, not queries. Body includes scope admission/finalization; inner excludes it. Both exclude Candid and host verification and are not whole billed-call costs. The 98 clear updates are separate calls, not DTS. Combined qualification remains separate from this standalone screen.

[All instructions](../../artifacts/2026-10-17-round8/hash-packed-retry/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round8/hash-packed-retry/comparison/population-memory.csv) · [raw run](../results/2026-10-17-135116/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round8/hash-packed-retry/candidate.json) · [comparison provenance](../../artifacts/2026-10-17-round8/hash-packed-retry/comparison/summary.json).

Comparison SHA-256: `82233bac9416706c4551194c79c577b835faa1dc97a38d3b69aa788b5c1c87a9`. Hash source SHA-256: `40ec0366449f03886447f80537748f51894dd446f47901c8728afd30138c6437`.
