# RTree inline-node screen: rejected

Against accepted `cf3cede` / full `055802`, this standalone transient-node change produced **0 improvements, 12 ties and 120 regressions in both body and inner instructions**. The complete RTree catalog covers 100, 10,000 and 100,000 entries in both placements: 132 cases, one candidate trial versus three control trials. Candidate repeatability is not established. Root rejected this change.

At 100,000 entries, cells show **control body/inner → candidate body/inner instructions**. Each row is one update except population, which totals 196 updates.

| Operation | Retained | Stable |
|---|---:|---:|
| Point hit | 2,148,610/2,063,336 → 2,258,826/2,173,552 | 1,537,120/1,451,479 → 1,647,336/1,561,695 |
| Point miss | 180,113/94,839 → 182,406/97,132 | 103,378/17,737 → 105,671/20,030 |
| Window search | 980,475/895,346 → 1,041,029/955,636 | 597,011/511,536 → 657,624/571,875 |
| Single insert | 1,191,059/1,105,169 → 1,209,791/1,123,901 | 1,196,116/1,110,004 → 1,215,291/1,129,179 |
| Single removal | 2,709,012/2,623,122 → 2,852,611/2,766,721 | 2,249,590/2,163,478 → 2,392,636/2,306,524 |
| Full scan, pages of 256 | 119,730,893/119,645,619 → 203,539,566/203,454,292 | 139,458,432/139,372,791 → 222,879,342/222,793,701 |
| Populate | 8,963,153,784/8,946,344,388 → 10,686,006,886/10,669,197,490 | 9,235,447,941/9,218,557,187 → 10,928,626,013/10,911,750,767 |

The largest relative loss is the retained 100k full scan above: **+70.00% body / +70.05% inner**. Small trees also regress: retained 100-entry batch removal rises 1,100,744/1,014,885 → 1,645,814/1,559,955 (+49.52%/+53.71%). Only `len` and `is-empty` tie across all sizes and placements. [All 120 residuals](../../artifacts/2026-10-17-round7/rtree/comparison/regressions.csv) remain visible.

All **7,920 operation-memory and 120 population-memory metrics are unchanged**. At 100k, allocated block bytes are 10,848,000 in both placements. Wasm/stable capacities are 28,639,232/65,536 bytes retained and 18,153,472/11,862,016 bytes stable. These are committed snapshots, not transient allocation peaks or dirty pages.

Reads run inside updates. Body includes scope entry/finalization; inner excludes it; neither includes Candid or host verification or measures the whole billed call. Full paged scans loop within one update with an in-memory cursor, not client pagination across messages. [25 native checks passed](../../artifacts/2026-10-17-round7/rtree/native-execution.json); [execution and source guards completed](../../artifacts/2026-10-17-round7/rtree/completed.json). This correctness evidence does not change the rejected performance result.

[Full instructions](../../artifacts/2026-10-17-round7/rtree/comparison/instructions.csv) · [memory](../../artifacts/2026-10-17-round7/rtree/comparison/population-memory.csv) · [raw run](../results/2026-10-17-111349/merged/api.json.gz) · [candidate/source identity](../../artifacts/2026-10-17-round7/rtree/candidate.json) · [source patch](../../../experiments/2026-10-17-round7/rtree/candidate.patch) · [comparison provenance](../../artifacts/2026-10-17-round7/rtree/comparison/summary.json).

Comparison SHA-256: `b737c6bf42667fbcebcdf4a1adbf8664722e6cf7c44d5027bcc1b2958bbfdb6a`. Candidate source SHA-256: `c68a30b5e9ac04b0736be35b9ea3d13b34230c0f1d9290f119f292369ce23311`.
