# RTree caller-owned working-node screen

This successor improves **88 cases, ties 12 and regresses 32 in both instruction intervals**, versus accepted `cf3cede` / `055802`. It places the transient working node in caller-owned storage instead of returning a large node through the callback; it is separate from the [rejected inline-array screen](bench-2026-10-17-111349-comparison.md). Selected for combined qualification; final acceptance remains pending. The complete 132-case RTree catalog covers all three sizes and both placements, with one candidate trial versus three control trials; repeatability is unestablished.

At 100k entries, cells show **control body/inner → candidate body/inner instructions**. Each row is one update except population, which totals 196 updates.

| Operation | Retained | Stable |
|---|---:|---:|
| Point hit | 2,148,610/2,063,336 → 2,089,813/2,004,539 | 1,537,120/1,451,479 → 1,478,323/1,392,682 |
| Point miss | 180,113/94,839 → 179,671/94,397 | 103,378/17,737 → 102,936/17,295 |
| Window search | 980,475/895,346 → 950,636/865,243 | 597,011/511,536 → 567,231/481,482 |
| Single insert | 1,191,059/1,105,169 → 1,186,476/1,100,586 | 1,196,116/1,110,004 → 1,191,976/1,105,864 |
| Single removal | 2,709,012/2,623,122 → 2,707,373/2,621,483 | 2,249,590/2,163,478 → 2,247,398/2,161,286 |
| 32 removals | 22,433,342/22,347,597 → 22,592,174/22,506,429 | 19,875,199/19,789,108 → 20,101,098/20,015,007 |
| Full scan, pages of 256 | 119,730,893/119,645,619 → 77,958,100/77,872,826 | 139,458,432/139,372,791 → 97,297,876/97,212,235 |
| Population | 8,963,153,784/8,946,344,388 → 8,561,954,745/8,545,145,349 | 9,235,447,941/9,218,557,187 → 8,804,573,872/8,787,698,626 |

At 100k, full-scan body improves **34.89% retained / 30.23% stable**, point-hit 2.74%/3.83%, window 3.04%/4.99%, and population 4.48%/4.67%. Removal batches remain a tradeoff: at 100 entries body rises **6.00%/5.64%**, at 10k 2.39%/2.75%, and at 100k 0.71%/1.14%. The worst retained 100-entry batch rises 1,100,744/1,014,885 → 1,166,754/1,080,895 (+66,010; +6.00% body/+6.50% inner). Largest absolute loss: stable 100k batch +225,899 instructions. [All 32 residuals](../../artifacts/2026-10-17-round7/rtree-caller/comparison/regressions.csv) are retained.

All **7,920 operation-memory and 120 population-memory metrics tie** with control. Committed snapshots exclude transient buffer peaks, traffic and dirty pages. [25 native checks passed](../../artifacts/2026-10-17-round7/rtree-caller/native-execution.json); [guards and cleanup completed](../../artifacts/2026-10-17-round7/rtree-caller/completed.json). The source keeps the persisted format unchanged; codegen investigation and persisted-corpus proof remain follow-up work if selected, not established by this screen.

Reads execute inside updates. Full paged scans loop within one update with an in-memory cursor, not client pagination across messages. Body includes scope entry/finalization; inner excludes it. Both exclude Candid and host verification and are not whole billed-call costs.

[Full instructions](../../artifacts/2026-10-17-round7/rtree-caller/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round7/rtree-caller/comparison/population-memory.csv) · [raw run](../results/2026-10-17-112950/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round7/rtree-caller/candidate.json) · [patch](../../../experiments/2026-10-17-round7/rtree/caller.patch) · [comparison provenance](../../artifacts/2026-10-17-round7/rtree-caller/comparison/summary.json).

Comparison SHA-256: `b8f483670a16366ac2db44c24c4f5f17eec233f986234fedb26cd2649be11f32`. Source SHA-256: `fb4efc247b93ffd33ef13edd37324fcdfa7120aae12d32091ab83d5fadcd08c5`.
